//! The serial radius-1 clamp LoG: streams the source once, keeping three
//! blurred rows in a ring. Each blurred row is a vertical `[1, 2, 1]` pass
//! over three luma rows into `i16` sums, then a horizontal `[1, 2, 1]` pass
//! over those sums, both on the vector layer; the Laplacian row then reads
//! three blurred rows. Derived luma (YUYV, packed color) is decoded once
//! per row into a three-row [`LumaRing`].

use super::*;
use crate::lanes::{LaneStep, LumaRing, run_lanes};
use eidos_frame::vector::{I16x, U8Kernel, U8x, dispatch};

pub(crate) fn log_radius1_clamp_rows(
    src: &LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut LogRadius1Scratch,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    if width == 0 || height == 0 {
        return Ok(());
    }
    let last = height - 1;
    scratch.blurred.resize(width.saturating_mul(3), 0);
    scratch.sums.resize(width, 0);
    let derived = matches!(
        src.kind(),
        LumaSourceKind::Yuyv | LumaSourceKind::Uyvy | LumaSourceKind::PackedColor(_)
    );
    if derived {
        let reusable = scratch
            .luma
            .as_mut()
            .is_some_and(|ring| crate::scratch_pool::Reusable::reset(ring, width));
        if !reusable {
            scratch.luma = Some(LumaRing::new(width));
        }
    }
    let mut luma = if derived { scratch.luma.as_mut() } else { None };
    let (blurred, sums) = (&mut scratch.blurred, &mut scratch.sums);
    blur_ring_row(src, luma.as_deref_mut(), blurred, sums, 0)?;
    if height > 1 {
        blur_ring_row(src, luma.as_deref_mut(), blurred, sums, 1)?;
    }
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        // Blurred row `y + 1` takes the slot row `y - 2` held.
        if y >= 1
            && y < last
            && let Err(err) = blur_ring_row(src, luma.as_deref_mut(), blurred, sums, y + 1)
        {
            result = Err(err);
            return;
        }
        let ring: &[u8] = blurred;
        let row = |yy: usize| &ring[yy % 3 * width..][..width];
        laplacian_luma_buffer_row(
            row(y.saturating_sub(1)),
            row(y),
            row((y + 1).min(last)),
            dst_row.data(),
        );
    });
    result
}

/// The Rayon route of [`log_radius1_clamp_rows`] for native luma: every
/// row-executor task keeps its own three blurred rows from `pool` and blurs
/// its one-row halo on entry, so the output is the serial route's. `None`
/// for derived rows or work the scheduler keeps serial.
pub(crate) fn log_radius1_clamp_rows_parallel(
    src: &LumaRows<'_>,
    dst: &mut eidos_core::FrameLease,
    pool: &eidos_frame::worker_scratch::WorkerScratchPool<LogBand>,
) -> EidosResult<Option<eidos_frame::row_execution::RowExecutionReport>> {
    let (width, height) = (src.width(), src.len());
    if width == 0
        || !matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12)
        || !eidos_frame::row_execution::auto_prefers_rayon(height, width.saturating_mul(height))
    {
        return Ok(None);
    }
    let last = height - 1;
    let report = eidos_frame::row_execution::for_each_visible_row_mut_with_state(
        dst,
        0,
        crate::scratch_pool::task_scratch(pool, width),
        |band, y, dst_row| {
            let band = &mut **band;
            let ys = [y.saturating_sub(1), y, (y + 1).min(last)];
            for yy in ys {
                if band.tags[yy % 3] != yy {
                    blur_ring_row(src, None, &mut band.blurred, &mut band.sums, yy)?;
                    band.tags[yy % 3] = yy;
                }
            }
            let ring = &band.blurred;
            let row = |yy: usize| &ring[yy % 3 * width..][..width];
            laplacian_luma_buffer_row(row(ys[0]), row(ys[1]), row(ys[2]), &mut dst_row[..width]);
            Ok(())
        },
    )?;
    Ok(Some(report))
}

/// Blurs source row `y` into its slot of the `blurred` ring, decoding
/// derived luma into `luma` first.
fn blur_ring_row(
    src: &LumaRows<'_>,
    luma: Option<&mut LumaRing<3>>,
    blurred: &mut [u8],
    sums: &mut [i16],
    y: usize,
) -> EidosResult<()> {
    let width = src.width();
    let last = src.len() - 1;
    let ys = [y.saturating_sub(1), y, (y + 1).min(last)];
    let native;
    let rows: [&[u8]; 3] = match luma {
        Some(ring) => {
            for yy in ys {
                ring.ensure(src, yy)?;
            }
            let ring = &*ring;
            ys.map(|yy| ring.row(yy))
        }
        None => {
            native = [src.row(ys[0])?, src.row(ys[1])?, src.row(ys[2])?];
            let [a, b, c] = native.each_ref().map(|row| row.data().get(..width));
            match (a, b, c) {
                (Some(a), Some(b), Some(c)) => [a, b, c],
                _ => {
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "luma source row is shorter than visible width",
                    });
                }
            }
        }
    };
    blur_radius1_row(rows, sums, &mut blurred[y % 3 * width..][..width]);
    Ok(())
}

/// One blurred row from three luma rows: `(v[x-1] + 2v[x] + v[x+1] + 8) >> 4`
/// over the vertical sums `v = top + 2 * middle + bottom`, columns clamped.
/// Sums reach `4080 + 8`, so `i16` lanes hold them.
pub(crate) fn blur_radius1_row(rows: [&[u8]; 3], sums: &mut [i16], out: &mut [u8]) {
    let width = out.len();
    let sums = &mut sums[..width];
    dispatch(VerticalSums {
        rows: rows.map(|row| &row[..width]),
        sums: &mut *sums,
    });
    let count = width.saturating_sub(2);
    let start = 1.min(width);
    let sums = &*sums;
    dispatch(HorizontalBlur {
        taps: [
            &sums[..count],
            &sums[start.min(sums.len())..][..count],
            &sums[(2).min(sums.len())..][..count],
        ],
        out: &mut out[start..start + count],
    });
    for x in [0, width.saturating_sub(1)].into_iter().take(width) {
        let left = i32::from(sums[x.saturating_sub(1)]);
        let right = i32::from(sums[(x + 1).min(width - 1)]);
        out[x] = ((left + 2 * i32::from(sums[x]) + right + 8) >> 4) as u8;
    }
}

struct VerticalSums<'a> {
    rows: [&'a [u8]; 3],
    sums: &'a mut [i16],
}

impl LaneStep for VerticalSums<'_> {
    #[inline(always)]
    fn step<V: U8x>(&mut self, x: usize) {
        let lanes = x..x + V::LANES;
        let [top, middle, bottom] = self.rows;
        let t = V::load(&top[lanes.clone()]).widen();
        let m = V::load(&middle[lanes.clone()]).widen();
        let b = V::load(&bottom[lanes.clone()]).widen();
        V::store_i16_wide(
            [
                t[0].wrapping_add(b[0]).wrapping_add(m[0].shl::<1>()),
                t[1].wrapping_add(b[1]).wrapping_add(m[1].shl::<1>()),
            ],
            &mut self.sums[lanes],
        );
    }
}

impl U8Kernel for VerticalSums<'_> {
    type Output = ();

    #[inline(always)]
    fn run<V: U8x>(mut self) {
        let width = self.sums.len();
        for row in self.rows {
            assert_eq!(row.len(), width);
        }
        run_lanes::<V, _>(&mut self, 0, width);
    }
}

struct HorizontalBlur<'a> {
    /// The sums shifted by zero, one and two columns.
    taps: [&'a [i16]; 3],
    out: &'a mut [u8],
}

impl LaneStep for HorizontalBlur<'_> {
    #[inline(always)]
    fn step<V: U8x>(&mut self, x: usize) {
        let lanes = x..x + V::LANES;
        let [left, center, right] = self.taps;
        let l = V::load_i16_wide(&left[lanes.clone()]);
        let c = V::load_i16_wide(&center[lanes.clone()]);
        let r = V::load_i16_wide(&right[lanes.clone()]);
        let rounding = <V::I16 as I16x>::splat(8);
        V::narrow_sat([
            l[0].wrapping_add(r[0])
                .wrapping_add(c[0].shl::<1>())
                .wrapping_add(rounding)
                .shr::<4>(),
            l[1].wrapping_add(r[1])
                .wrapping_add(c[1].shl::<1>())
                .wrapping_add(rounding)
                .shr::<4>(),
        ])
        .store(&mut self.out[lanes]);
    }
}

impl U8Kernel for HorizontalBlur<'_> {
    type Output = ();

    #[inline(always)]
    fn run<V: U8x>(mut self) {
        let count = self.out.len();
        for tap in self.taps {
            assert_eq!(tap.len(), count);
        }
        run_lanes::<V, _>(&mut self, 0, count);
    }
}

/// Writes one Laplacian output row from three blurred rows; vector builds
/// run it on the vector layer and note the backend that wrote it.
pub(crate) fn laplacian_luma_buffer_row(top: &[u8], center: &[u8], bottom: &[u8], dst: &mut [u8]) {
    let width = top.len().min(center.len()).min(bottom.len()).min(dst.len());
    if width == 0 {
        return;
    }
    if cfg!(any(feature = "simd", feature = "x86", feature = "neon")) {
        laplacian_clamp_row_vector([top, center, bottom], width, dst);
        return;
    }
    dst[0] = laplacian_luma_slices(top, center, bottom, 0, 0, width.min(2) - 1);
    for x in 1..width.saturating_sub(1) {
        dst[x] = laplacian_luma_slices(top, center, bottom, x - 1, x, x + 1);
    }
    if width > 1 {
        let x = width - 1;
        dst[x] = laplacian_luma_slices(top, center, bottom, x - 1, x, x);
    }
}
