#[allow(unused_imports)]
use eidos_core::prelude::*;

pub(super) fn reduce_full_tile_rows_stats_swar32<const TILE: usize>(
    rows: &[&[u8]],
    width: usize,
    raw_min: &mut [u8],
    raw_max: &mut [u8],
    raw_mean: &mut [u8],
    need_mean: bool,
) -> (usize, u8, u8) {
    let mut row_min = u8::MAX;
    let mut row_max = 0u8;
    if TILE == 2 {
        let r0 = rows[0];
        let r1 = rows[1];
        if ((r0.as_ptr() as usize) & 3) != 0 || ((r1.as_ptr() as usize) & 3) != 0 {
            return (0, row_min, row_max);
        }
        let words = width / 4;
        let mut tx = 0usize;
        for w in 0..words {
            #[allow(unsafe_code)]
            let (a, b) = unsafe {
                (
                    u32::from_le(core::ptr::read(r0.as_ptr().cast::<u32>().add(w))),
                    u32::from_le(core::ptr::read(r1.as_ptr().cast::<u32>().add(w))),
                )
            };
            let a0 = (a & 0xFF) as u8;
            let a1 = ((a >> 8) & 0xFF) as u8;
            let b0 = (b & 0xFF) as u8;
            let b1 = ((b >> 8) & 0xFF) as u8;
            let mn0 = a0.min(a1).min(b0.min(b1));
            let mx0 = a0.max(a1).max(b0.max(b1));
            raw_min[tx] = mn0;
            raw_max[tx] = mx0;
            if need_mean {
                let s0 = u32::from(a0) + u32::from(a1) + u32::from(b0) + u32::from(b1);
                raw_mean[tx] = ((s0 + 2) >> 2) as u8;
            }
            let a2 = ((a >> 16) & 0xFF) as u8;
            let a3 = (a >> 24) as u8;
            let b2 = ((b >> 16) & 0xFF) as u8;
            let b3 = (b >> 24) as u8;
            let mn1 = a2.min(a3).min(b2.min(b3));
            let mx1 = a2.max(a3).max(b2.max(b3));
            raw_min[tx + 1] = mn1;
            raw_max[tx + 1] = mx1;
            row_min = row_min.min(mn0.min(mn1));
            row_max = row_max.max(mx0.max(mx1));
            if need_mean {
                let s1 = u32::from(a2) + u32::from(a3) + u32::from(b2) + u32::from(b3);
                raw_mean[tx + 1] = ((s1 + 2) >> 2) as u8;
            }
            tx += 2;
        }
        return (tx, row_min, row_max);
    }
    if TILE == 4 {
        if rows.iter().any(|r| ((r.as_ptr() as usize) & 3) != 0) {
            return (0, row_min, row_max);
        }
        let words = width / 4;
        for tx in 0..words {
            let mut mn = u8::MAX;
            let mut mx = 0u8;
            let mut sum = 0u32;
            for r in rows {
                #[allow(unsafe_code)]
                let v = unsafe { u32::from_le(core::ptr::read(r.as_ptr().cast::<u32>().add(tx))) };
                let p0 = (v & 0xFF) as u8;
                let p1 = ((v >> 8) & 0xFF) as u8;
                let p2 = ((v >> 16) & 0xFF) as u8;
                let p3 = (v >> 24) as u8;
                mn = mn.min(p0.min(p1).min(p2.min(p3)));
                mx = mx.max(p0.max(p1).max(p2.max(p3)));
                if need_mean {
                    let pair = (v & 0x00FF_00FF) + ((v >> 8) & 0x00FF_00FF);
                    sum += (pair & 0xFFFF) + (pair >> 16);
                }
            }
            raw_min[tx] = mn;
            raw_max[tx] = mx;
            row_min = row_min.min(mn);
            row_max = row_max.max(mx);
            if need_mean {
                raw_mean[tx] = ((sum + 8) >> 4) as u8;
            }
        }
        return (words, row_min, row_max);
    }
    (0, row_min, row_max)
}

/// Fused 32-bit SWAR 2x2 box downscale + `TILE = 2` tile `(min, max, mean)`
/// reduction for aligned 1-bpp source planes on 32-bit MCUs, eliminating the
/// second pass over `ring_slot`.
#[allow(clippy::too_many_arguments)]
pub(super) fn box2_tile_row_stats_swar32(
    src_data: &[u8],
    src_stride: usize,
    width: usize,
    y0: usize,
    ring_slot: &mut [u8],
    ring_stride: usize,
    raw_min: &mut [u8],
    raw_max: &mut [u8],
    raw_mean: &mut [u8],
    need_mean: bool,
) -> (u8, u8) {
    #[inline(always)]
    fn box2_pair_swar(top: u32, bot: u32) -> (u8, u8) {
        let sum = (top & 0x00FF_00FF)
            + ((top >> 8) & 0x00FF_00FF)
            + (bot & 0x00FF_00FF)
            + ((bot >> 8) & 0x00FF_00FF)
            + 0x0002_0002;
        (((sum >> 2) & 0xFF) as u8, ((sum >> 18) & 0xFF) as u8)
    }

    let s0 = (y0 * 2) * src_stride;
    let s1 = s0 + src_stride;
    let s2 = s1 + src_stride;
    let s3 = s2 + src_stride;
    let mut row_min = u8::MAX;
    let mut row_max = 0u8;
    let groups = width / 4;
    let src_ptr = src_data.as_ptr();
    let dst0_ptr = ring_slot.as_mut_ptr();
    let dst1_ptr = ring_slot[ring_stride..].as_mut_ptr();

    let mut tx = 0usize;
    for g in 0..groups {
        let w = g * 2;
        #[allow(unsafe_code)]
        let (t0a, t0b, b0a, b0b, t1a, t1b, b1a, b1b) = unsafe {
            let p0 = src_ptr.add(s0).cast::<u32>();
            let p1 = src_ptr.add(s1).cast::<u32>();
            let p2 = src_ptr.add(s2).cast::<u32>();
            let p3 = src_ptr.add(s3).cast::<u32>();
            (
                u32::from_le(core::ptr::read(p0.add(w))),
                u32::from_le(core::ptr::read(p0.add(w + 1))),
                u32::from_le(core::ptr::read(p1.add(w))),
                u32::from_le(core::ptr::read(p1.add(w + 1))),
                u32::from_le(core::ptr::read(p2.add(w))),
                u32::from_le(core::ptr::read(p2.add(w + 1))),
                u32::from_le(core::ptr::read(p3.add(w))),
                u32::from_le(core::ptr::read(p3.add(w + 1))),
            )
        };
        let (a0, a1) = box2_pair_swar(t0a, b0a);
        let (a2, a3) = box2_pair_swar(t0b, b0b);
        let (c0, c1) = box2_pair_swar(t1a, b1a);
        let (c2, c3) = box2_pair_swar(t1b, b1b);
        let out0 =
            u32::from(a0) | (u32::from(a1) << 8) | (u32::from(a2) << 16) | (u32::from(a3) << 24);
        let out1 =
            u32::from(c0) | (u32::from(c1) << 8) | (u32::from(c2) << 16) | (u32::from(c3) << 24);
        #[allow(unsafe_code)]
        unsafe {
            core::ptr::write(dst0_ptr.cast::<u32>().add(g), out0.to_le());
            core::ptr::write(dst1_ptr.cast::<u32>().add(g), out1.to_le());
        }
        let mn0 = a0.min(a1).min(c0.min(c1));
        let mx0 = a0.max(a1).max(c0.max(c1));
        raw_min[tx] = mn0;
        raw_max[tx] = mx0;
        if need_mean {
            let m0 = (u32::from(a0) + u32::from(a1) + u32::from(c0) + u32::from(c1) + 2) >> 2;
            raw_mean[tx] = m0 as u8;
        }
        let mn1 = a2.min(a3).min(c2.min(c3));
        let mx1 = a2.max(a3).max(c2.max(c3));
        raw_min[tx + 1] = mn1;
        raw_max[tx + 1] = mx1;
        if need_mean {
            let m1 = (u32::from(a2) + u32::from(a3) + u32::from(c2) + u32::from(c3) + 2) >> 2;
            raw_mean[tx + 1] = m1 as u8;
        }
        row_min = row_min.min(mn0.min(mn1));
        row_max = row_max.max(mx0.max(mx1));
        tx += 2;
    }

    let x = groups * 4;
    if x < width {
        for r in 0..2 {
            let r_top = ((y0 + r) * 2) * src_stride;
            let r_bot = r_top + src_stride;
            let dst = &mut ring_slot[r * ring_stride..r * ring_stride + width];
            for col in x..width {
                let sx = col * 2;
                let sum = u16::from(src_data[r_top + sx])
                    + u16::from(src_data[r_top + sx + 1])
                    + u16::from(src_data[r_bot + sx])
                    + u16::from(src_data[r_bot + sx + 1]);
                dst[col] = ((sum + 2) >> 2) as u8;
            }
        }
        let tw = width.div_ceil(2);
        while tx < tw {
            let x0 = tx * 2;
            let x1 = (x0 + 2).min(width);
            let mut mn = u8::MAX;
            let mut mx = 0u8;
            let mut sum = 0u32;
            for r in 0..2 {
                let row = &ring_slot[r * ring_stride..r * ring_stride + width];
                for &px in &row[x0..x1] {
                    mn = mn.min(px);
                    mx = mx.max(px);
                    sum += u32::from(px);
                }
            }
            raw_min[tx] = mn;
            raw_max[tx] = mx;
            row_min = row_min.min(mn);
            row_max = row_max.max(mx);
            if need_mean {
                let count = ((x1 - x0) * 2) as u32;
                raw_mean[tx] = ((sum + (count >> 1)) / count.max(1)) as u8;
            }
            tx += 1;
        }
    }
    (row_min, row_max)
}
