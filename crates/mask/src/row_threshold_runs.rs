#[cfg(all(feature = "neon", target_arch = "aarch64"))]
use core::arch::aarch64 as neon_arch;
#[allow(unused_imports)]
use eidos_core::prelude::*;
#[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
use eidos_frame::armv7::neon as neon_arch;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TileRectStatsConfig;

pub struct TileRectStatsCollector {
    config: TileRectStatsConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tile8StatsConfig;

pub struct Tile8StatsCollector {
    config: Tile8StatsConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tile8PairStatsConfig;

pub struct Tile8PairStatsCollector {
    config: Tile8PairStatsConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tile8SumConfig;

pub struct Tile8SumCollector {
    config: Tile8SumConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tile8PairSumConfig;

pub struct Tile8PairSumCollector {
    config: Tile8PairSumConfig,
}

impl TileRectStatsCollector {
    pub fn new(config: TileRectStatsConfig) -> Self {
        Self { config }
    }

    #[allow(dead_code)]
    pub fn config(&self) -> TileRectStatsConfig {
        self.config
    }
}

impl Default for TileRectStatsCollector {
    fn default() -> Self {
        Self::new(TileRectStatsConfig)
    }
}

impl Tile8StatsCollector {
    pub fn new(config: Tile8StatsConfig) -> Self {
        Self { config }
    }

    #[allow(dead_code)]
    pub fn config(&self) -> Tile8StatsConfig {
        self.config
    }
}

impl Default for Tile8StatsCollector {
    fn default() -> Self {
        Self::new(Tile8StatsConfig)
    }
}

impl Tile8PairStatsCollector {
    pub fn new(config: Tile8PairStatsConfig) -> Self {
        Self { config }
    }

    #[allow(dead_code)]
    pub fn config(&self) -> Tile8PairStatsConfig {
        self.config
    }
}

impl Default for Tile8PairStatsCollector {
    fn default() -> Self {
        Self::new(Tile8PairStatsConfig)
    }
}

impl Tile8SumCollector {
    pub fn new(config: Tile8SumConfig) -> Self {
        Self { config }
    }

    #[allow(dead_code)]
    pub fn config(&self) -> Tile8SumConfig {
        self.config
    }
}

impl Default for Tile8SumCollector {
    fn default() -> Self {
        Self::new(Tile8SumConfig)
    }
}

impl Tile8PairSumCollector {
    pub fn new(config: Tile8PairSumConfig) -> Self {
        Self { config }
    }

    #[allow(dead_code)]
    pub fn config(&self) -> Tile8PairSumConfig {
        self.config
    }
}

impl Default for Tile8PairSumCollector {
    fn default() -> Self {
        Self::new(Tile8PairSumConfig)
    }
}

#[cfg(test)]
mod tests {}

#[derive(Debug)]
pub struct RowThresholdBitmask16Args<'a> {
    pub row: &'a [u8],
    pub x0: usize,
    pub cutoff: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RowThresholdBitmask16Config;

pub struct RowThresholdBitmask16Reader;

impl RowThresholdBitmask16Reader {
    pub fn new(_config: RowThresholdBitmask16Config) -> Self {
        Self
    }

    #[allow(unsafe_code)]
    pub fn read(
        &self,
        args: RowThresholdBitmask16Args<'_>,
        _scratch: &mut RowThresholdBitmask16Scratch,
    ) -> RowThresholdBitmask16Report {
        #[cfg(all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        ))]
        if eidos_frame::neon_ready() && args.x0.saturating_add(16) <= args.row.len() {
            return unsafe { self.read_neon_aarch64(args.row, args.x0, args.cutoff) };
        }

        let mut bits = 0u16;
        for dx in 0..16 {
            let x = args.x0 + dx;
            if x < args.row.len() && args.row[x] <= args.cutoff {
                bits |= 1u16 << dx;
            }
        }
        RowThresholdBitmask16Report {
            bits,
            pixel_count: row_threshold_bit_count_u8(u64::from(bits)),
        }
    }

    #[cfg(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))]
    #[allow(unsafe_code)]
    unsafe fn read_neon_aarch64(
        &self,
        row: &[u8],
        x0: usize,
        cutoff: u8,
    ) -> RowThresholdBitmask16Report {
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        use core::arch::aarch64::*;
        #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
        use eidos_frame::armv7::neon::*;

        let values = unsafe { vld1q_u8(row.as_ptr().add(x0)) };
        let maskv = unsafe { vcleq_u8(values, vdupq_n_u8(cutoff)) };
        let bits = unsafe { neon_movemask16_u8(maskv) };
        RowThresholdBitmask16Report {
            bits,
            pixel_count: row_threshold_bit_count_u8(u64::from(bits)),
        }
    }
}

impl Default for RowThresholdBitmask16Reader {
    fn default() -> Self {
        Self::new(RowThresholdBitmask16Config)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RowThresholdBitmask16Report {
    pub bits: u16,
    pub pixel_count: u8,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RowThresholdBitmask16Scratch;

#[derive(Debug)]
pub struct RowThresholdBitmask32CutoffsArgs<'a> {
    pub gray: &'a [u8],
    pub row_base: usize,
    pub x0: usize,
    pub cutoff0: u8,
    pub cutoff1: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RowThresholdBitmask32Report {
    pub bits: u32,
    pub pixel_count: u8,
}

#[derive(Debug)]
pub struct RowThresholdBitmask32SameCutoffArgs<'a> {
    pub gray: &'a [u8],
    pub row_base: usize,
    pub x0: usize,
    pub cutoff: u8,
}

#[derive(Debug)]
pub struct RowThresholdBitmask64CutoffsArgs<'a> {
    pub gray: &'a [u8],
    pub row_base: usize,
    pub x0: usize,
    pub cutoffs: [u8; 4],
    pub count: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RowThresholdBitmask64Report {
    pub bits: u64,
    pub pixel_count: u8,
}

#[derive(Debug)]
pub struct RowThresholdBitmask64SameCutoffArgs<'a> {
    pub gray: &'a [u8],
    pub row_base: usize,
    pub x0: usize,
    pub cutoff: u8,
    pub count: usize,
}

pub struct RowThresholdBitmaskWideReader {
    bitmask16: RowThresholdBitmask16Reader,
}

impl RowThresholdBitmaskWideReader {
    pub fn new() -> Self {
        Self {
            bitmask16: RowThresholdBitmask16Reader,
        }
    }

    pub fn read_same_cutoff_u32(
        &self,
        args: RowThresholdBitmask32SameCutoffArgs<'_>,
        scratch: &mut RowThresholdBitmaskWideScratch,
    ) -> RowThresholdBitmask32Report {
        let bits0 = self.read_chunk(args.gray, args.row_base, args.x0, args.cutoff, scratch);
        let bits1 = self.read_chunk(
            args.gray,
            args.row_base,
            args.x0.saturating_add(16),
            args.cutoff,
            scratch,
        );
        let bits = u32::from(bits0) | (u32::from(bits1) << 16);
        RowThresholdBitmask32Report {
            bits,
            pixel_count: row_threshold_bit_count_u8(u64::from(bits)),
        }
    }

    pub fn read_cutoffs_u32(
        &self,
        args: RowThresholdBitmask32CutoffsArgs<'_>,
        scratch: &mut RowThresholdBitmaskWideScratch,
    ) -> RowThresholdBitmask32Report {
        let bits0 = self.read_chunk(args.gray, args.row_base, args.x0, args.cutoff0, scratch);
        let bits1 = self.read_chunk(
            args.gray,
            args.row_base,
            args.x0.saturating_add(16),
            args.cutoff1,
            scratch,
        );
        let bits = u32::from(bits0) | (u32::from(bits1) << 16);
        RowThresholdBitmask32Report {
            bits,
            pixel_count: row_threshold_bit_count_u8(u64::from(bits)),
        }
    }

    #[allow(unsafe_code)]
    pub fn read_same_cutoff_u64(
        &self,
        args: RowThresholdBitmask64SameCutoffArgs<'_>,
        scratch: &mut RowThresholdBitmaskWideScratch,
    ) -> RowThresholdBitmask64Report {
        #[cfg(all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        ))]
        if eidos_frame::neon_ready()
            && args.count > 1
            && args.count <= 4
            && args
                .row_base
                .saturating_add(args.x0)
                .saturating_add(args.count * 16)
                <= args.gray.len()
        {
            return unsafe {
                read_same_cutoff_u64_neon_aarch64(
                    args.gray,
                    args.row_base + args.x0,
                    args.cutoff,
                    args.count,
                )
            };
        }

        let mut bits = 0u64;
        for index in 0..args.count.min(4) {
            bits |= u64::from(self.read_chunk(
                args.gray,
                args.row_base,
                args.x0.saturating_add(index * 16),
                args.cutoff,
                scratch,
            )) << (index * 16);
        }
        RowThresholdBitmask64Report {
            bits,
            pixel_count: row_threshold_bit_count_u8(bits),
        }
    }

    pub fn read_cutoffs_u64(
        &self,
        args: RowThresholdBitmask64CutoffsArgs<'_>,
        scratch: &mut RowThresholdBitmaskWideScratch,
    ) -> RowThresholdBitmask64Report {
        let mut bits = 0u64;
        for (index, cutoff) in args
            .cutoffs
            .iter()
            .copied()
            .enumerate()
            .take(args.count.min(4))
        {
            bits |= u64::from(self.read_chunk(
                args.gray,
                args.row_base,
                args.x0.saturating_add(index * 16),
                cutoff,
                scratch,
            )) << (index * 16);
        }
        RowThresholdBitmask64Report {
            bits,
            pixel_count: row_threshold_bit_count_u8(bits),
        }
    }

    fn read_chunk(
        &self,
        gray: &[u8],
        row_base: usize,
        x0: usize,
        cutoff: u8,
        scratch: &mut RowThresholdBitmaskWideScratch,
    ) -> u16 {
        if row_base >= gray.len() {
            return 0;
        }
        self.bitmask16
            .read(
                RowThresholdBitmask16Args {
                    row: &gray[row_base..],
                    x0,
                    cutoff,
                },
                &mut scratch.bitmask16,
            )
            .bits
    }
}

impl Default for RowThresholdBitmaskWideReader {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RowThresholdBitmaskWideScratch {
    bitmask16: RowThresholdBitmask16Scratch,
}

#[inline(always)]
fn row_threshold_bit_count_u8(bits: u64) -> u8 {
    bits.count_ones() as u8
}

#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
#[allow(unsafe_code)]
unsafe fn read_same_cutoff_u64_neon_aarch64(
    gray: &[u8],
    start: usize,
    cutoff: u8,
    count: usize,
) -> RowThresholdBitmask64Report {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    use core::arch::aarch64::*;
    #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
    use eidos_frame::armv7::neon::*;

    let cutv = unsafe { vdupq_n_u8(cutoff) };
    let mut bits = 0u64;
    for index in 0..count.min(4) {
        let values = unsafe { vld1q_u8(gray.as_ptr().add(start + index * 16)) };
        let maskv = unsafe { vcleq_u8(values, cutv) };
        bits |= u64::from(unsafe { neon_movemask16_u8(maskv) }) << (index * 16);
    }
    RowThresholdBitmask64Report {
        bits,
        pixel_count: row_threshold_bit_count_u8(bits),
    }
}

#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
#[allow(unsafe_code)]
unsafe fn neon_movemask16_u8(maskv: neon_arch::uint8x16_t) -> u16 {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    use core::arch::aarch64::*;
    #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
    use eidos_frame::armv7::neon::*;

    let weights8 = unsafe { vcreate_u8(0x8040_2010_0804_0201) };
    let weights = unsafe { vcombine_u8(weights8, weights8) };
    let masked = unsafe { vandq_u8(maskv, weights) };
    let pair16 = unsafe { vpaddlq_u8(masked) };
    let pair32 = unsafe { vpaddlq_u16(pair16) };
    let pair64 = unsafe { vpaddlq_u32(pair32) };
    let lo = unsafe { vgetq_lane_u64::<0>(pair64) as u16 };
    let hi = unsafe { vgetq_lane_u64::<1>(pair64) as u16 };
    lo | (hi << 8)
}
