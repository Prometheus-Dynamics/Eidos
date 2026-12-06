//! Motion row kernels on the shared vector lanes.
//!
//! Each kernel is written once over [`U8x`] and runs on whatever backend
//! [`eidos_frame::vector::dispatch`] selects; row tails and frame edges run
//! the same code on [`Lane1`]. Luma is derived per register with the scalar
//! rule `(77r + 150g + 29b) >> 8`, so every backend is byte-identical to the
//! scalar rows.

use eidos_core::CvBackendKind;
use eidos_core::EidosError;
use eidos_frame::vector::{I16x, Lane1, Map2, U8Kernel, U8x, dispatch, map2_row};
use eidos_frame::{LumaRow, LumaSourceKind, PackedChannels};

use crate::{DifferenceMode, EidosResult};

/// The backend [`dispatch`] selects on this build and CPU, for once-per-frame
/// route choices.
pub(crate) fn selected_backend() -> CvBackendKind {
    struct Probe;
    impl U8Kernel for Probe {
        type Output = ();
        fn run<V: U8x>(self) {}
    }
    dispatch(Probe).1
}

/// Whether a kernel that splits packed pixels runs on the lanes, checked
/// once per frame. Backends that split channels natively (AVX2, NEON)
/// always take them and SSE2 and the portable arrays never do; `wide` takes
/// them where the operation measured faster there, which the caller passes
/// as `wide`.
pub(crate) fn packed_lanes(wide: bool) -> bool {
    struct Probe;
    impl U8Kernel for Probe {
        type Output = bool;
        fn run<V: U8x>(self) -> bool {
            V::FAST_CHANNEL_SPLIT
        }
    }
    let (native, backend) = dispatch(Probe);
    native || (wide && backend == CvBackendKind::PortableSimd)
}

/// Whether YUYV luma is split on the lanes with `U8x::load2` on `wide`,
/// whose native unzip made pair rows 2.2-2.8x faster than `eidos_frame`'s
/// strided rows on x86-64 and 1.2-1.9x on the CM5. Every other backend
/// keeps the strided rows: the lanes measured 1.15x slower on AVX2.
const WIDE_YUYV: bool = true;

/// How a luma row is stored, for sources the vector loads can split.
#[derive(Clone, Copy, Debug)]
pub(crate) enum LumaLayout {
    Native,
    Packed(PackedChannels),
    /// Luma at the even bytes of YUYV pairs, only where [`WIDE_YUYV`] puts
    /// it on the lanes.
    Yuyv,
}

impl LumaLayout {
    pub(crate) fn of(kind: LumaSourceKind) -> Option<Self> {
        match kind {
            LumaSourceKind::Native | LumaSourceKind::Nv12 => Some(Self::Native),
            LumaSourceKind::PackedColor(channels) => Some(Self::Packed(channels)),
            LumaSourceKind::Yuyv => (WIDE_YUYV
                && selected_backend() == CvBackendKind::PortableSimd)
                .then_some(Self::Yuyv),
            LumaSourceKind::Uyvy => None,
        }
    }

    pub(crate) fn bytes_per_pixel(self) -> usize {
        match self {
            Self::Native => 1,
            Self::Packed(channels) => channels.bytes_per_pixel(),
            Self::Yuyv => 2,
        }
    }
}

/// Loads the luma of `W::LANES` pixels starting at pixel `x` of a row.
/// Row kernels are instantiated per loader, so same-layout pairs, the common
/// case, carry no per-register layout branch.
trait LumaLoad: Copy {
    fn load<W: U8x>(self, row: &[u8], x: usize) -> W;
}

/// Packed pixels of `BPP` bytes (`3` = RGB/BGR, `4` = RGBA/BGRA) with hoisted
/// Rec.601 weights `(w0, 150, w2)` for channels `(0, 1, 2)`.
#[derive(Clone, Copy)]
struct PackedLoad<const BPP: usize> {
    w0: i16,
    w2: i16,
}

impl<const BPP: usize> LumaLoad for PackedLoad<BPP> {
    #[inline(always)]
    fn load<W: U8x>(self, row: &[u8], x: usize) -> W {
        let src = &row[x * BPP..];
        if BPP == 3 {
            let channels = W::load3(src);
            packed_luma_weighted(channels[0], channels[1], channels[2], self.w0, self.w2)
        } else {
            let channels = W::load4(src);
            packed_luma_weighted(channels[0], channels[1], channels[2], self.w0, self.w2)
        }
    }
}

/// YUYV pairs: luma is the even byte of each pixel.
#[derive(Clone, Copy)]
struct YuyvLoad;

impl LumaLoad for YuyvLoad {
    #[inline(always)]
    fn load<W: U8x>(self, row: &[u8], x: usize) -> W {
        W::load2(&row[2 * x..])[0]
    }
}

/// A luma row: its layout and at least `width` pixels of bytes.
#[derive(Clone, Copy)]
pub(crate) struct LumaSlice<'a> {
    pub(crate) layout: LumaLayout,
    pub(crate) data: &'a [u8],
}

impl<'a> LumaSlice<'a> {
    /// The first `width` pixels of `data` stored as `kind`, or `None` when
    /// the layout has no vector loads.
    pub(crate) fn new(
        kind: LumaSourceKind,
        data: &'a [u8],
        width: usize,
    ) -> EidosResult<Option<Self>> {
        let Some(layout) = LumaLayout::of(kind) else {
            return Ok(None);
        };
        let data = data
            .get(..width.saturating_mul(layout.bytes_per_pixel()))
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "motion luma row is shorter than its width",
            })?;
        Ok(Some(Self { layout, data }))
    }

    /// [`LumaSlice::new`] for one side of a pair whose other side is a
    /// native luma row. The lanes split YUYV luma on every backend, so a
    /// mixed pair takes the vector rows here instead of the per-pixel route
    /// that [`LumaSlice::new`] falls back to off `wide`.
    pub(crate) fn new_mixed(
        kind: LumaSourceKind,
        data: &'a [u8],
        width: usize,
    ) -> EidosResult<Option<Self>> {
        if kind != LumaSourceKind::Yuyv {
            return Self::new(kind, data, width);
        }
        let data =
            data.get(..width.saturating_mul(2))
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "motion luma row is shorter than its width",
                })?;
        Ok(Some(Self {
            layout: LumaLayout::Yuyv,
            data,
        }))
    }

    /// [`LumaSlice::new`] over a luma row's visible pixels.
    pub(crate) fn of_row(row: LumaRow<'a>) -> EidosResult<Option<Self>> {
        Self::new(row.kind(), row.data(), row.width())
    }

    /// The row from pixel `x` on.
    pub(crate) fn skip(self, x: usize) -> Self {
        Self {
            layout: self.layout,
            data: &self.data[x * self.layout.bytes_per_pixel()..],
        }
    }
}

/// `(w0 * c0 + 150 * c1 + w2 * c2) >> 8`. The sum reaches 65280, so it wraps in
/// the signed 16-bit lanes; the arithmetic shift then smears the sign bit, which
/// the mask clears.
///
/// Kernel code avoids closures and `array::map`: they compile to separate
/// functions without the backend's target features, and the intrinsics in
/// them stop inlining.
#[inline(always)]
fn packed_luma_weighted<V: U8x>(c0: V, c1: V, c2: V, w0: i16, w2: i16) -> V {
    let [c0_0, c0_1] = c0.widen();
    let [c1_0, c1_1] = c1.widen();
    let [c2_0, c2_1] = c2.widen();
    V::narrow_sat([
        luma_half(c0_0, c1_0, c2_0, w0, w2),
        luma_half(c0_1, c1_1, c2_1, w0, w2),
    ])
}

#[inline(always)]
fn luma_half<I: I16x>(c0: I, c1: I, c2: I, w0: i16, w2: i16) -> I {
    c0.wrapping_mul(I::splat(w0))
        .wrapping_add(c1.wrapping_mul(I::splat(150)))
        .wrapping_add(c2.wrapping_mul(I::splat(w2)))
        .shr::<8>()
        .and(I::splat(0xFF))
}

/// Runs `block` over `width` pixels in full registers. A ragged end reruns
/// the last register-width span, overlapping the one before it; outputs are
/// pure functions of separate inputs, so the rewrite is idempotent. Rows
/// narrower than a register run one lane at a time.
#[inline(always)]
fn for_each_block<V: U8x>(width: usize, mut block: impl Pixels) {
    if width < V::LANES {
        for x in 0..width {
            block.run::<Lane1>(x);
        }
        return;
    }
    let mut x = 0;
    while x + V::LANES < width {
        block.run::<V>(x);
        x += V::LANES;
    }
    block.run::<V>(width - V::LANES);
}

/// A per-pixel row kernel: `run` handles `W::LANES` pixels from `x`.
trait Pixels {
    fn run<W: U8x>(&mut self, x: usize);
}

/// A lane-wise operation on the previous and current luma.
trait PairOp: Copy {
    fn apply<W: U8x>(self, prev: W, current: W) -> W;

    /// Writes a native row without the lanes when a faster scalar row
    /// exists for the selected backend; returns whether it did.
    fn scalar_native_row(self, _prev: &[u8], _current: &[u8], _dst: &mut [u8]) -> bool {
        false
    }
}

/// Extracts `width` derived luma pixels of `layout` into `dst` on the best
/// available backend, returning that backend.
fn extract_luma(layout: LumaLayout, src: &[u8], width: usize, dst: &mut [u8]) -> CvBackendKind {
    struct Extract<'a, L> {
        loader: L,
        src: &'a [u8],
        width: usize,
        dst: &'a mut [u8],
    }
    struct Blocks<'a, 'b, L> {
        loader: L,
        src: &'b [u8],
        dst: &'a mut [u8],
    }
    impl<L: LumaLoad> Pixels for Blocks<'_, '_, L> {
        #[inline(always)]
        fn run<W: U8x>(&mut self, x: usize) {
            self.loader.load::<W>(self.src, x).store(&mut self.dst[x..]);
        }
    }
    impl<L: LumaLoad> U8Kernel for Extract<'_, L> {
        type Output = ();
        #[inline(always)]
        fn run<V: U8x>(self) {
            for_each_block::<V>(
                self.width,
                Blocks {
                    loader: self.loader,
                    src: self.src,
                    dst: self.dst,
                },
            );
        }
    }
    match layout {
        LumaLayout::Native => {
            dst[..width].copy_from_slice(&src[..width]);
            selected_backend()
        }
        LumaLayout::Packed(PackedChannels::Rgb) => {
            dispatch(Extract {
                loader: PackedLoad::<3> { w0: 77, w2: 29 },
                src,
                width,
                dst,
            })
            .1
        }
        LumaLayout::Packed(PackedChannels::Bgr) => {
            dispatch(Extract {
                loader: PackedLoad::<3> { w0: 29, w2: 77 },
                src,
                width,
                dst,
            })
            .1
        }
        LumaLayout::Packed(PackedChannels::Rgba) => {
            dispatch(Extract {
                loader: PackedLoad::<4> { w0: 77, w2: 29 },
                src,
                width,
                dst,
            })
            .1
        }
        LumaLayout::Packed(PackedChannels::Bgra) => {
            dispatch(Extract {
                loader: PackedLoad::<4> { w0: 29, w2: 77 },
                src,
                width,
                dst,
            })
            .1
        }
        LumaLayout::Yuyv => {
            dispatch(Extract {
                loader: YuyvLoad,
                src,
                width,
                dst,
            })
            .1
        }
    }
}

/// Writes `op(prev, current)` for `width` pixels on the best available
/// backend and returns it.
fn pair_row<O: PairOp>(
    op: O,
    prev: LumaSlice<'_>,
    current: LumaSlice<'_>,
    width: usize,
    dst: &mut [u8],
) -> CvBackendKind {
    if let (LumaLayout::Native, LumaLayout::Native) = (prev.layout, current.layout) {
        return native_pair_row(op, prev.data, current.data, width, dst);
    }
    const TILE: usize = 256;
    let prev_bpp = prev.layout.bytes_per_pixel();
    let curr_bpp = current.layout.bytes_per_pixel();
    let mut prev_tile = [0u8; TILE];
    let mut curr_tile = [0u8; TILE];
    let mut backend = None;
    let mut offset = 0;
    while offset < width {
        let len = (width - offset).min(TILE);
        let prev_luma = if matches!(prev.layout, LumaLayout::Native) {
            &prev.data[offset..offset + len]
        } else {
            backend = Some(extract_luma(
                prev.layout,
                &prev.data[offset * prev_bpp..],
                len,
                &mut prev_tile[..len],
            ));
            &prev_tile[..len]
        };
        let curr_luma = if matches!(current.layout, LumaLayout::Native) {
            &current.data[offset..offset + len]
        } else {
            backend = Some(extract_luma(
                current.layout,
                &current.data[offset * curr_bpp..],
                len,
                &mut curr_tile[..len],
            ));
            &curr_tile[..len]
        };
        let row_backend = native_pair_row(
            op,
            prev_luma,
            curr_luma,
            len,
            &mut dst[offset..offset + len],
        );
        backend.get_or_insert(row_backend);
        offset += len;
    }
    backend.unwrap_or_else(selected_backend)
}

/// Sums `|current - prev|` over `width` native luma pixels on the best
/// available backend.
fn sum_abs_diff_native(prev: &[u8], current: &[u8], width: usize) -> (u64, CvBackendKind) {
    struct Sum<'a> {
        prev: &'a [u8],
        current: &'a [u8],
        width: usize,
    }
    impl U8Kernel for Sum<'_> {
        type Output = u64;
        #[inline(always)]
        fn run<V: U8x>(self) -> u64 {
            let full = self.width / V::LANES * V::LANES;
            let mut total = 0u64;
            let mut x = 0;
            while x < full {
                let end = full.min(x + 128 * V::LANES);
                let zero = <V::I16 as I16x>::splat(0);
                let (mut first, mut second) = (zero, zero);
                while x < end {
                    let delta = V::load(&self.current[x..]).abs_diff(V::load(&self.prev[x..]));
                    let [a, b] = delta.widen();
                    first = first.wrapping_add(a);
                    second = second.wrapping_add(b);
                    x += V::LANES;
                }
                total += lane_sum::<V>(first, second);
            }
            for x in full..self.width {
                total += u64::from(self.current[x].abs_diff(self.prev[x]));
            }
            total
        }
    }
    dispatch(Sum {
        prev,
        current,
        width,
    })
}

/// Sums `|current - prev|` over `width` pixels on the best available backend
/// and returns the sum and the backend.
///
/// The lanes have no horizontal add: deltas accumulate in 16-bit lanes for
/// up to 128 registers (`128 * 255` fits `i16`), whose low and high bytes
/// are then narrowed out and summed.
pub(crate) fn sum_abs_diff_row(
    prev: LumaSlice<'_>,
    current: LumaSlice<'_>,
    width: usize,
) -> (u64, CvBackendKind) {
    if let (LumaLayout::Native, LumaLayout::Native) = (prev.layout, current.layout) {
        return sum_abs_diff_native(prev.data, current.data, width);
    }
    const TILE: usize = 256;
    let prev_bpp = prev.layout.bytes_per_pixel();
    let curr_bpp = current.layout.bytes_per_pixel();
    let mut prev_tile = [0u8; TILE];
    let mut curr_tile = [0u8; TILE];
    let mut total = 0u64;
    let mut backend = None;
    let mut offset = 0;
    while offset < width {
        let len = (width - offset).min(TILE);
        let prev_luma = if matches!(prev.layout, LumaLayout::Native) {
            &prev.data[offset..offset + len]
        } else {
            backend = Some(extract_luma(
                prev.layout,
                &prev.data[offset * prev_bpp..],
                len,
                &mut prev_tile[..len],
            ));
            &prev_tile[..len]
        };
        let curr_luma = if matches!(current.layout, LumaLayout::Native) {
            &current.data[offset..offset + len]
        } else {
            backend = Some(extract_luma(
                current.layout,
                &current.data[offset * curr_bpp..],
                len,
                &mut curr_tile[..len],
            ));
            &curr_tile[..len]
        };
        let (tile_sum, sum_backend) = sum_abs_diff_native(prev_luma, curr_luma, len);
        total += tile_sum;
        backend.get_or_insert(sum_backend);
        offset += len;
    }
    (total, backend.unwrap_or_else(selected_backend))
}

/// Sum of every lane of two non-negative 16-bit registers, through their
/// low and high bytes.
#[inline(always)]
fn lane_sum<V: U8x>(first: V::I16, second: V::I16) -> u64 {
    let byte = <V::I16 as I16x>::splat(0xFF);
    let low = V::narrow_sat([first.and(byte), second.and(byte)]);
    let high = V::narrow_sat([first.shr::<8>(), second.shr::<8>()]);
    let mut bytes = [0u8; 64];
    low.store(&mut bytes);
    let low: u64 = bytes[..V::LANES]
        .iter()
        .map(|&value| u64::from(value))
        .sum();
    high.store(&mut bytes);
    let high: u64 = bytes[..V::LANES]
        .iter()
        .map(|&value| u64::from(value))
        .sum();
    low + (high << 8)
}

/// Native pairs run the layer's own slice driver, whose chunked iteration
/// carries fewer bounds checks than the indexed loaders.
fn native_pair_row<O: PairOp>(
    op: O,
    prev: &[u8],
    current: &[u8],
    width: usize,
    dst: &mut [u8],
) -> CvBackendKind {
    #[derive(Clone, Copy)]
    struct Lanewise<O>(O);
    impl<O: PairOp> Map2 for Lanewise<O> {
        #[inline(always)]
        fn apply<W: U8x>(self, prev: W, current: W) -> W {
            self.0.apply(prev, current)
        }
    }
    let (prev, current, dst) = (&prev[..width], &current[..width], &mut dst[..width]);
    if op.scalar_native_row(prev, current, dst) {
        return CvBackendKind::ScalarSpecialized;
    }
    map2_row(Lanewise(op), prev, current, dst)
}

#[derive(Clone, Copy)]
struct AbsDiff;

impl PairOp for AbsDiff {
    #[inline(always)]
    fn apply<W: U8x>(self, prev: W, current: W) -> W {
        current.abs_diff(prev)
    }

    /// Without vector intrinsics the portable arrays measured ~15% slower
    /// than `eidos_frame`'s scalar native row, which LLVM vectorizes itself.
    fn scalar_native_row(self, prev: &[u8], current: &[u8], dst: &mut [u8]) -> bool {
        if selected_backend() != CvBackendKind::ScalarSpecialized {
            return false;
        }
        eidos_frame::grayscale_arithmetic_native_row(
            eidos_frame::GrayscaleArithmeticMode::AbsDiff,
            None,
            current,
            prev,
            dst,
        );
        true
    }
}

/// 255 where the delta of `MODE` (0 absolute, 1 current brighter, 2 current
/// darker) exceeds the threshold, else 0.
#[derive(Clone, Copy)]
struct Exceeds<const MODE: u8>(u8);

impl<const MODE: u8> PairOp for Exceeds<MODE> {
    #[inline(always)]
    fn apply<W: U8x>(self, prev: W, current: W) -> W {
        let delta = match MODE {
            0 => current.abs_diff(prev),
            1 => current.saturating_sub(prev),
            _ => prev.saturating_sub(current),
        };
        delta.gt_mask(W::splat(self.0))
    }
}

/// Hysteresis states of the absolute luma delta: 0 below `low`, 1 (weak)
/// from `low`, 2 (strong) from `high`.
#[derive(Clone, Copy)]
struct ThresholdState {
    low: u8,
    high: u8,
}

impl PairOp for ThresholdState {
    #[inline(always)]
    fn apply<W: U8x>(self, prev: W, current: W) -> W {
        let delta = current.abs_diff(prev);
        let one = W::splat(1);
        at_least(delta, self.low)
            .and(one)
            .saturating_add(at_least(delta, self.high).and(one))
    }
}

/// A pointwise luma-pair row operation.
#[derive(Clone, Copy, Debug)]
pub(crate) enum PairRow {
    /// `|current - prev|`.
    AbsDiff,
    /// 255 where the mode's delta exceeds the threshold, else 0.
    Exceeds(DifferenceMode, u8),
}

/// Writes `op` for `width` pixels on the best available backend and
/// returns it.
pub(crate) fn run_pair_row(
    op: PairRow,
    prev: LumaSlice<'_>,
    current: LumaSlice<'_>,
    width: usize,
    dst: &mut [u8],
) -> CvBackendKind {
    match op {
        PairRow::AbsDiff => pair_row(AbsDiff, prev, current, width, dst),
        PairRow::Exceeds(DifferenceMode::Absolute, threshold) => {
            pair_row(Exceeds::<0>(threshold), prev, current, width, dst)
        }
        PairRow::Exceeds(DifferenceMode::CurrentBrighter, threshold) => {
            pair_row(Exceeds::<1>(threshold), prev, current, width, dst)
        }
        PairRow::Exceeds(DifferenceMode::CurrentDarker, threshold) => {
            pair_row(Exceeds::<2>(threshold), prev, current, width, dst)
        }
    }
}

/// Writes the [`ThresholdState`] of `width` pixels on the best available
/// backend and returns it.
pub(crate) fn threshold_state_row(
    low: u8,
    high: u8,
    prev: LumaSlice<'_>,
    current: LumaSlice<'_>,
    width: usize,
    state: &mut [u8],
) -> CvBackendKind {
    pair_row(ThresholdState { low, high }, prev, current, width, state)
}

/// All-ones lanes where `value >= level`.
#[inline(always)]
fn at_least<W: U8x>(value: W, level: u8) -> W {
    value.max(W::splat(level)).eq_mask(value)
}

/// Runs a 3x3 stencil over `width` pixels. `run(left, x, right)` handles
/// `W::LANES` pixels from `x`, reading neighbors at `left` and `right`;
/// the frame edges replicate their border pixel. Interior registers end with
/// an overlapping one, as in [`for_each_block`].
#[inline(always)]
fn for_each_stencil_block<V: U8x>(width: usize, mut block: impl Stencil) {
    if width == 0 {
        return;
    }
    let last = width - 1;
    block.run::<Lane1>(0, 0, last.min(1));
    if width == 1 {
        return;
    }
    if width >= V::LANES + 2 {
        let mut x = 1;
        while x + V::LANES < last {
            block.run::<V>(x - 1, x, x + 1);
            x += V::LANES;
        }
        let x = last - V::LANES;
        block.run::<V>(x - 1, x, x + 1);
    } else {
        for x in 1..last {
            block.run::<Lane1>(x - 1, x, x + 1);
        }
    }
    block.run::<Lane1>(last - 1, last, last);
}

trait Stencil {
    fn run<W: U8x>(&mut self, left: usize, x: usize, right: usize);
}

/// Largest state among a row's `left`, `x` and `right` neighbors.
#[inline(always)]
fn horizontal_max<W: U8x>(row: &[u8], left: usize, x: usize, right: usize) -> W {
    W::load(&row[left..])
        .max(W::load(&row[x..]))
        .max(W::load(&row[right..]))
}

/// 255 where `center` is weak or strong and `neighborhood` (the 3x3 maximum)
/// is strong.
#[inline(always)]
fn hysteresis_hit<W: U8x>(center: W, neighborhood: W) -> W {
    center
        .eq_mask(W::splat(0))
        .not()
        .and(neighborhood.eq_mask(W::splat(2)))
}

/// Writes the hysteresis mask of the middle row of three threshold-state
/// rows on the best available backend and returns it.
pub(crate) fn hysteresis_mask_row(rows: [&[u8]; 3], width: usize, dst: &mut [u8]) -> CvBackendKind {
    struct Row<'a> {
        rows: [&'a [u8]; 3],
        width: usize,
        dst: &'a mut [u8],
    }
    impl Stencil for Row<'_> {
        #[inline(always)]
        fn run<W: U8x>(&mut self, left: usize, x: usize, right: usize) {
            let [above, center, below] = self.rows;
            let neighborhood = horizontal_max::<W>(above, left, x, right)
                .max(horizontal_max(center, left, x, right))
                .max(horizontal_max(below, left, x, right));
            hysteresis_hit(W::load(&center[x..]), neighborhood).store(&mut self.dst[x..]);
        }
    }
    impl U8Kernel for Row<'_> {
        type Output = ();
        #[inline(always)]
        fn run<V: U8x>(self) {
            for_each_stencil_block::<V>(self.width, self);
        }
    }
    dispatch(Row { rows, width, dst }).1
}

/// Writes the hysteresis masks of rows 1 and 2 of four threshold-state rows,
/// sharing their neighborhoods, and returns the backend that ran.
pub(crate) fn hysteresis_mask_row_pair(
    rows: [&[u8]; 4],
    width: usize,
    first: &mut [u8],
    second: &mut [u8],
) -> CvBackendKind {
    struct Rows<'a> {
        rows: [&'a [u8]; 4],
        width: usize,
        first: &'a mut [u8],
        second: &'a mut [u8],
    }
    impl Stencil for Rows<'_> {
        #[inline(always)]
        fn run<W: U8x>(&mut self, left: usize, x: usize, right: usize) {
            let [r0, r1, r2, r3] = self.rows;
            let shared =
                horizontal_max::<W>(r1, left, x, right).max(horizontal_max(r2, left, x, right));
            let (h0, h3) = (
                horizontal_max::<W>(r0, left, x, right),
                horizontal_max::<W>(r3, left, x, right),
            );
            hysteresis_hit(W::load(&r1[x..]), shared.max(h0)).store(&mut self.first[x..]);
            hysteresis_hit(W::load(&r2[x..]), shared.max(h3)).store(&mut self.second[x..]);
        }
    }
    impl U8Kernel for Rows<'_> {
        type Output = ();
        #[inline(always)]
        fn run<V: U8x>(self) {
            for_each_stencil_block::<V>(self.width, self);
        }
    }
    dispatch(Rows {
        rows,
        width,
        first,
        second,
    })
    .1
}

#[cfg(test)]
mod tests;
