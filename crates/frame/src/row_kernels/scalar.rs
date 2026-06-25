//! Scalar row-kernel facade.
//!
//! These functions delegate to the current frame-owned scalar/dispatch helpers.
//! New CV crates should depend on this facade instead of reaching into
//! operation-local row loops.

use crate::{EidosResult, PackedChannels, PackedOverlayBlendMode};
use eidos_core::Rgba8;

pub fn fill_u8(width: usize, row: &mut [u8], value: u8) {
    crate::pixels::fill_u8_row(width, row, value);
}

pub fn saturating_sub_constant_u8(width: usize, row: &mut [u8], value: u8) {
    crate::pixels::saturating_sub_constant_u8_row(width, row, value);
}

pub fn masked_saturating_add_else_sub_u8(
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    add_value: u8,
    sub_value: u8,
) {
    crate::pixels::masked_saturating_add_else_sub_u8_row(width, mask, row, add_value, sub_value);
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

pub fn sum_absdiff_packed_luma_pair(
    prev_channels: PackedChannels,
    current_channels: PackedChannels,
    width: usize,
    prev: &[u8],
    current: &[u8],
) -> u64 {
    crate::pixels::sum_abs_diff_packed_luma_pair_row(
        prev_channels,
        current_channels,
        width,
        prev,
        current,
    )
}

pub fn absdiff_packed_luma_pair(
    prev_channels: PackedChannels,
    current_channels: PackedChannels,
    width: usize,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) {
    crate::pixels::abs_diff_packed_luma_pair_row(
        prev_channels,
        current_channels,
        width,
        prev,
        current,
        dst,
    );
}

#[allow(clippy::too_many_arguments)]
pub fn threshold_state_packed_luma_pair(
    low: u8,
    high: u8,
    prev_channels: PackedChannels,
    current_channels: PackedChannels,
    width: usize,
    prev: &[u8],
    current: &[u8],
    state: &mut [u8],
) {
    crate::pixels::threshold_state_packed_luma_pair_row(
        low,
        high,
        prev_channels,
        current_channels,
        width,
        prev,
        current,
        state,
    );
}

pub fn mask_highlight_replace_packed(
    channels: PackedChannels,
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    r: u8,
    g: u8,
    b: u8,
) -> bool {
    crate::pixels::mask_highlight_replace_packed_row(channels, width, mask, row, r, g, b)
}

pub fn mask_highlight_average_packed(
    channels: PackedChannels,
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    r: u8,
    g: u8,
    b: u8,
) -> bool {
    crate::pixels::mask_highlight_average_packed_row(channels, width, mask, row, r, g, b)
}

pub fn mask_highlight_additive_packed(
    channels: PackedChannels,
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    r: u8,
    g: u8,
    b: u8,
) -> bool {
    crate::pixels::mask_highlight_additive_packed_row(channels, width, mask, row, r, g, b)
}

pub fn mask_apply_rgba_replace_packed(
    channels: PackedChannels,
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    color: Rgba8,
) -> bool {
    crate::pixels::mask_apply_rgba_replace_packed_row(channels, width, mask, row, color)
}

pub fn source_over_packed4(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> bool {
    crate::pixels::source_over_packed4_row(src_channels, dst_channels, width, src, dst)
}

pub fn additive_packed4(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> bool {
    crate::pixels::additive_packed4_row(src_channels, dst_channels, width, src, dst)
}

pub fn overlay_packed(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
    blend: PackedOverlayBlendMode,
) -> EidosResult<()> {
    crate::pixels::overlay_packed_row(src_channels, dst_channels, width, src, dst, blend)
}
