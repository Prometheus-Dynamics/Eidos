//! Scalar row-kernel facade.
//!
//! These functions delegate to the current frame-owned scalar/dispatch helpers.
//! New CV crates should depend on this facade instead of reaching into
//! operation-local row loops.

use crate::{EidosResult, PackedChannels};

pub fn fill_u8(width: usize, row: &mut [u8], value: u8) {
    crate::pixels::fill_u8_row(width, row, value);
}

pub fn copy_u8(width: usize, src: &[u8], dst: &mut [u8]) -> EidosResult<usize> {
    crate::pixels::copy_u8_row(width, src, dst)
}

pub fn copy_packed(
    channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> EidosResult<usize> {
    crate::pixels::copy_packed_row(channels, width, src, dst)
}

pub fn packed_luma(channels: PackedChannels, width: usize, src: &[u8], dst: &mut [u8]) {
    crate::pixels::packed_luma_row(channels, width, src, dst);
}

pub fn threshold_luma(level: u8, src: &[u8], dst: &mut [u8]) {
    crate::pixels::threshold_luma_native_row(level, src, dst);
}

pub fn threshold_luma_strided(level: u8, stride: usize, width: usize, src: &[u8], dst: &mut [u8]) {
    crate::pixels::threshold_luma_strided_row(level, stride, width, src, dst);
}

pub fn absdiff_u8(width: usize, lhs: &[u8], rhs: &[u8], dst: &mut [u8]) -> EidosResult<usize> {
    crate::pixels::abs_diff_u8_row(width, lhs, rhs, dst)
}

pub fn sum_absdiff_luma(prev: &[u8], current: &[u8]) -> u64 {
    crate::pixels::sum_abs_diff_native_row(prev, current)
}
