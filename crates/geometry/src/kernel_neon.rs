#![allow(unsafe_code)]
//! NEON lanes for the cubic and Lanczos3 tap sums.
//!
//! Every lane carries one independent running sum and takes its additions in
//! the portable order, so the results match the scalar path bit for bit:
//! `vfmaq` is the same fused step as `f32::mul_add` on this target. A pixel
//! with a tap outside the source stays on the scalar path, which owns the
//! border rules.

use crate::PointF;
use crate::interp_weights::{MAX_TAPS, SeparableKernel};
use core::arch::aarch64::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;
#[allow(unused_imports)]
use eidos_core::{EidosError, EidosResult};

/// Four bytes as `f32` lanes, the first byte in lane 0.
#[inline]
#[target_feature(enable = "neon")]
fn float_lanes(bytes: [u8; 4]) -> float32x4_t {
    let wide = vmovl_u8(vcreate_u8(u64::from(u32::from_le_bytes(bytes))));
    vcvtq_f32_u32(vmovl_u16(vget_low_u16(wide)))
}

/// The byte at `index` of each of up to four rows; a missing row reads zero.
#[inline]
fn row_lanes(rows: &[&[u8]], index: usize) -> [u8; 4] {
    let mut bytes = [0u8; 4];
    for (byte, row) in bytes.iter_mut().zip(rows) {
        *byte = row[index];
    }
    bytes
}

/// A cubic or Lanczos3 sample whose taps all lie inside the source, or
/// `None` when the scalar path has to take the point.
#[inline]
// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every call drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
pub(crate) fn sample_interior(
    rows: &eidos_core::VisibleRows<'_>,
    width: usize,
    height: usize,
    bpp: usize,
    point: PointF,
    kernel: SeparableKernel,
) -> EidosResult<Option<[u8; 4]>> {
    if !point.x.is_finite() || !point.y.is_finite() {
        return Ok(None);
    }
    let taps = kernel.taps();
    let x_floor = point.x.floor();
    let y_floor = point.y.floor();
    let x_first = (x_floor as i32).saturating_sub(kernel.lead());
    let y_first = (y_floor as i32).saturating_sub(kernel.lead());
    let inside = x_first >= 0
        && y_first >= 0
        && (x_first as usize).saturating_add(taps) <= width
        && (y_first as usize).saturating_add(taps) <= height;
    if !inside {
        return Ok(None);
    }
    let start = x_first as usize * bpp;
    let mut pixels: [&[u8]; MAX_TAPS] = [&[]; MAX_TAPS];
    for (ky, pixel_row) in pixels.iter_mut().enumerate().take(taps) {
        let row = rows
            .row(y_first as usize + ky)
            .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                reason: "warp source row is outside frame data",
            })?
            .data();
        *pixel_row = row.get(start..start + taps * bpp).ok_or_else(|| {
            EidosError::InvalidFrameDescriptor {
                reason: "warp source pixel is outside row data",
            }
        })?;
    }
    let wx = kernel.weights(point.x - x_floor);
    let wy = kernel.weights(point.y - y_floor);
    // SAFETY: NEON is baseline on aarch64.
    Ok(Some(unsafe {
        if bpp == 1 {
            sample_luma_taps(&pixels[..taps], &wx, &wy)
        } else {
            sample_packed_taps(&pixels[..taps], &wx, &wy, bpp)
        }
    }))
}

/// One channel: a lane per source row, so up to four horizontal sums run
/// together and the vertical sum then takes them in row order.
#[target_feature(enable = "neon")]
fn sample_luma_taps(pixels: &[&[u8]], wx: &[f32; MAX_TAPS], wy: &[f32; MAX_TAPS]) -> [u8; 4] {
    let taps = pixels.len();
    let mut horizontal = [0.0f32; 8];
    for (block, chunk) in pixels.chunks(4).enumerate() {
        let mut sums = vdupq_n_f32(0.0);
        for (k, &weight) in wx.iter().enumerate().take(taps) {
            sums = vfmaq_n_f32(sums, float_lanes(row_lanes(chunk, k)), weight);
        }
        // SAFETY: `block` is 0 or 1, and four lanes fit from 0 and from 4.
        unsafe { vst1q_f32(horizontal.as_mut_ptr().add(block * 4), sums) };
    }
    let mut sum = 0.0f32;
    for (value, &weight) in horizontal.iter().zip(wy).take(taps) {
        sum = value.mul_add(weight, sum);
    }
    let mut out = [0u8; 4];
    out[0] = sum.round().clamp(0.0, 255.0) as u8;
    out
}

/// Two to four channels: a lane per channel for both passes.
#[target_feature(enable = "neon")]
fn sample_packed_taps(
    pixels: &[&[u8]],
    wx: &[f32; MAX_TAPS],
    wy: &[f32; MAX_TAPS],
    bpp: usize,
) -> [u8; 4] {
    let taps = pixels.len();
    let mut sums = vdupq_n_f32(0.0);
    for (row, &row_weight) in pixels.iter().zip(wy) {
        let mut horizontal = vdupq_n_f32(0.0);
        for (pixel, &weight) in row.chunks_exact(bpp).zip(wx).take(taps) {
            let mut bytes = [0u8; 4];
            bytes[..bpp].copy_from_slice(pixel);
            horizontal = vfmaq_n_f32(horizontal, float_lanes(bytes), weight);
        }
        sums = vfmaq_n_f32(sums, horizontal, row_weight);
    }
    let rounded = vminq_f32(
        vmaxq_f32(vrndaq_f32(sums), vdupq_n_f32(0.0)),
        vdupq_n_f32(255.0),
    );
    let mut lanes = [0u32; 4];
    // SAFETY: `lanes` holds four `u32`.
    unsafe { vst1q_u32(lanes.as_mut_ptr(), vcvtq_u32_f32(rounded)) };
    let mut out = [0u8; 4];
    for (out, lane) in out.iter_mut().zip(lanes).take(bpp) {
        *out = lane as u8;
    }
    out
}

/// The separable fixed-point sum of one output channel: a lane per source
/// row, four rows at a time. Integer sums, so the grouping cannot change it.
#[inline]
pub(crate) fn resize_channel_sum(
    rows: &[&[u8]],
    y_coef: &[i16],
    x_index: &[u32],
    x_coef: &[i16],
    bpp: usize,
    channel: usize,
) -> i64 {
    // SAFETY: NEON is baseline on aarch64.
    unsafe { resize_channel_sum_lanes(rows, y_coef, x_index, x_coef, bpp, channel) }
}

#[target_feature(enable = "neon")]
fn resize_channel_sum_lanes(
    rows: &[&[u8]],
    y_coef: &[i16],
    x_index: &[u32],
    x_coef: &[i16],
    bpp: usize,
    channel: usize,
) -> i64 {
    let mut total = vdupq_n_s64(0);
    for (chunk, betas) in rows.chunks(4).zip(y_coef.chunks(4)) {
        let mut horizontal = vdupq_n_s32(0);
        for (&x, &alpha) in x_index.iter().zip(x_coef) {
            let bytes = row_lanes(chunk, x as usize * bpp + channel);
            let wide = vmovl_u8(vcreate_u8(u64::from(u32::from_le_bytes(bytes))));
            let lanes = vreinterpretq_s32_u32(vmovl_u16(vget_low_u16(wide)));
            horizontal = vmlaq_n_s32(horizontal, lanes, i32::from(alpha));
        }
        let mut beta = [0i32; 4];
        for (beta, &coef) in beta.iter_mut().zip(betas) {
            *beta = i32::from(coef);
        }
        // SAFETY: `beta` holds four `i32`.
        let beta = unsafe { vld1q_s32(beta.as_ptr()) };
        total = vmlal_s32(total, vget_low_s32(horizontal), vget_low_s32(beta));
        total = vmlal_high_s32(total, horizontal, beta);
    }
    vaddvq_s64(total)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resize::resize_channel_sum_scalar;
    use daedalus_accel::Backend::Neon64;
    use eidos_core::FrameLeaseCompat as _;
    use eidos_test_fixtures::{FixtureFormat, FixtureSize, FrameFixture};
    use std::vec::Vec;

    fn packed_frame(
        width: usize,
        height: usize,
        format: FixtureFormat,
        bpp: usize,
        bytes: &[u8],
    ) -> eidos_core::FrameLease {
        let mut frame = FrameFixture::new(FixtureSize {
            width: width as u32,
            height: height as u32,
        })
        .format(format)
        .stride_padding(3)
        .build()
        .expect("frame");
        let row_bytes = width * bpp;
        frame
            .visible_rows_mut(0)
            .expect("rows")
            .for_each_row_mut(|y, mut row| {
                row.data()[..row_bytes].copy_from_slice(&bytes[y * row_bytes..(y + 1) * row_bytes]);
            });
        frame
    }

    struct Lcg(u32);
    impl Lcg {
        fn next(&mut self) -> u32 {
            self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            self.0 >> 8
        }
    }

    const OPS: [&str; 6] = [
        "eidos.geometry.remap_cubic",
        "eidos.geometry.remap_lanczos3",
        "eidos.geometry.warp_affine_cubic",
        "eidos.geometry.warp_affine_lanczos3",
        "eidos.geometry.warp_perspective_cubic",
        "eidos.geometry.warp_perspective_lanczos3",
    ];

    #[test]
    fn interior_samples_match_the_scalar_kernels_exactly() {
        let ops = OPS.map(|op| (op, Neon64));
        crate::accel::conform_all(&ops, || {
            let mut rng = Lcg(7);
            let mut compared = 0usize;
            for (format, bpp) in [
                (FixtureFormat::Grey, 1usize),
                (FixtureFormat::Rgb3, 3),
                (FixtureFormat::Rgba, 4),
            ] {
                for width in (6usize..=72).chain([95, 127, 129, 257]) {
                    let height = 7 + width % 5;
                    let bytes = (0..width * height * bpp)
                        .map(|_| match rng.next() % 4 {
                            0 => 0,
                            1 => 255,
                            _ => rng.next() as u8,
                        })
                        .collect::<Vec<_>>();
                    let frame = packed_frame(width, height, format, bpp, &bytes);
                    let rows = frame.visible_rows(0).unwrap();
                    for kernel in [SeparableKernel::Cubic, SeparableKernel::Lanczos3] {
                        for _ in 0..64 {
                            let point = PointF {
                                x: (rng.next() % (width as u32 * 256)) as f32 / 256.0 - 1.0,
                                y: (rng.next() % (height as u32 * 256)) as f32 / 256.0 - 1.0,
                            };
                            let scalar = crate::warp::sample_kernel_scalar(
                                &rows,
                                width,
                                height,
                                bpp,
                                eidos_sampling::BorderMode::Clamp,
                                point,
                                kernel,
                            )
                            .unwrap();
                            let lanes =
                                sample_interior(&rows, width, height, bpp, point, kernel).unwrap();
                            if let Some(lanes) = lanes {
                                assert_eq!(lanes, scalar, "{width} {bpp} {kernel:?} {point:?}");
                                compared += 1;
                            }
                        }
                    }
                }
            }
            assert!(compared > 10_000, "only {compared} interior samples");
        });
    }

    #[test]
    fn resize_sums_match_the_scalar_sums_exactly() {
        crate::accel::conform_all(
            &[
                ("eidos.geometry.resize_cubic", Neon64),
                ("eidos.geometry.resize_lanczos3", Neon64),
            ],
            || {
                let mut rng = Lcg(11);
                for width in (1usize..=72).chain([95, 127, 129, 257]) {
                    for (taps, bpp) in [(4usize, 1usize), (4, 3), (6, 1), (6, 4)] {
                        let rows_data: Vec<Vec<u8>> = (0..taps)
                            .map(|_| {
                                (0..width * bpp)
                                    .map(|_| match rng.next() % 3 {
                                        0 => 255,
                                        _ => rng.next() as u8,
                                    })
                                    .collect()
                            })
                            .collect();
                        let rows: Vec<&[u8]> = rows_data.iter().map(Vec::as_slice).collect();
                        for _ in 0..16 {
                            let x_index: Vec<u32> =
                                (0..taps).map(|_| rng.next() % width as u32).collect();
                            let x_coef: Vec<i16> = (0..taps)
                                .map(|_| (rng.next() % 4096) as i16 - 2048)
                                .collect();
                            let y_coef: Vec<i16> = (0..taps)
                                .map(|_| (rng.next() % 4096) as i16 - 2048)
                                .collect();
                            for channel in 0..bpp {
                                assert_eq!(
                                    resize_channel_sum(
                                        &rows, &y_coef, &x_index, &x_coef, bpp, channel
                                    ),
                                    resize_channel_sum_scalar(
                                        &rows, &y_coef, &x_index, &x_coef, bpp, channel
                                    ),
                                );
                            }
                        }
                    }
                }
            },
        );
    }
}
