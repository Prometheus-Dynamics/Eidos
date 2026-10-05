unsafe fn binary_morphology_3x3_inner_row_neon(
    mode: BinaryMorphology3x3Mode,
    prev: &[u8],
    curr: &[u8],
    next: &[u8],
    dst: &mut [u8],
) {
    let len = prev.len().min(curr.len()).min(next.len()).min(dst.len());
    if len < 3 {
        return;
    }
    let mut x = 1usize;
    while x + 16 < len {
        let p0 = unsafe { load_u8x16(prev, x - 1) };
        let p1 = unsafe { load_u8x16(prev, x) };
        let p2 = unsafe { load_u8x16(prev, x + 1) };
        let c0 = unsafe { load_u8x16(curr, x - 1) };
        let c1 = unsafe { load_u8x16(curr, x) };
        let c2 = unsafe { load_u8x16(curr, x + 1) };
        let n0 = unsafe { load_u8x16(next, x - 1) };
        let n1 = unsafe { load_u8x16(next, x) };
        let n2 = unsafe { load_u8x16(next, x + 1) };
        let dilated = unsafe {
            nonzero_mask(vorrq_u8(
                vorrq_u8(vorrq_u8(p0, p1), vorrq_u8(p2, c0)),
                vorrq_u8(vorrq_u8(vorrq_u8(c1, c2), vorrq_u8(n0, n1)), n2),
            ))
        };
        let out = match mode {
            BinaryMorphology3x3Mode::Dilate => dilated,
            BinaryMorphology3x3Mode::Erode => unsafe {
                erode_3x3_masks(p0, p1, p2, c0, c1, c2, n0, n1, n2)
            },
            BinaryMorphology3x3Mode::Gradient => {
                let eroded = unsafe { erode_3x3_masks(p0, p1, p2, c0, c1, c2, n0, n1, n2) };
                vbicq_u8(dilated, eroded)
            }
        };
        unsafe { store_u8x16(dst, x, out) };
        x += 16;
    }
    while x < len - 1 {
        let dilated = prev[x - 1] != 0
            || prev[x] != 0
            || prev[x + 1] != 0
            || curr[x - 1] != 0
            || curr[x] != 0
            || curr[x + 1] != 0
            || next[x - 1] != 0
            || next[x] != 0
            || next[x + 1] != 0;
        let eroded = prev[x - 1] != 0
            && prev[x] != 0
            && prev[x + 1] != 0
            && curr[x - 1] != 0
            && curr[x] != 0
            && curr[x + 1] != 0
            && next[x - 1] != 0
            && next[x] != 0
            && next[x + 1] != 0;
        dst[x] = match mode {
            BinaryMorphology3x3Mode::Dilate => 0u8.wrapping_sub(dilated as u8),
            BinaryMorphology3x3Mode::Erode => 0u8.wrapping_sub(eroded as u8),
            BinaryMorphology3x3Mode::Gradient => 0u8.wrapping_sub((dilated && !eroded) as u8),
        };
        x += 1;
    }
}

unsafe fn horizontal_3tap_luma_row_u16_neon(data: &[u8], out: &mut [u16]) {
    let len = data.len().min(out.len());
    if len == 0 {
        return;
    }
    out[0] = 3 * u16::from(data[0]) + u16::from(data[len.min(2) - 1]);
    let mut x = 1usize;
    while x + 16 <= len.saturating_sub(1) {
        let left = unsafe { load_u8x16(data, x - 1) };
        let center = unsafe { load_u8x16(data, x) };
        let right = unsafe { load_u8x16(data, x + 1) };
        let lo = unsafe {
            horizontal_3tap_u16(vget_low_u8(left), vget_low_u8(center), vget_low_u8(right))
        };
        let hi = unsafe {
            horizontal_3tap_u16(
                vget_high_u8(left),
                vget_high_u8(center),
                vget_high_u8(right),
            )
        };
        vst1q_u16(out.as_mut_ptr().add(x), lo);
        vst1q_u16(out.as_mut_ptr().add(x + 8), hi);
        x += 16;
    }
    while x < len.saturating_sub(1) {
        out[x] = u16::from(data[x - 1]) + 2 * u16::from(data[x]) + u16::from(data[x + 1]);
        x += 1;
    }
    if len > 1 {
        out[len - 1] = u16::from(data[len - 2]) + 3 * u16::from(data[len - 1]);
    }
}

unsafe fn horizontal_3tap_luma_row_u32_neon(data: &[u8], out: &mut [u32]) {
    let len = data.len().min(out.len());
    if len == 0 {
        return;
    }
    out[0] = 3 * u32::from(data[0]) + u32::from(data[len.min(2) - 1]);
    let mut x = 1usize;
    while x + 8 <= len.saturating_sub(1) {
        let left = vld1_u8(data.as_ptr().add(x - 1));
        let center = vld1_u8(data.as_ptr().add(x));
        let right = vld1_u8(data.as_ptr().add(x + 1));
        let sum = unsafe { horizontal_3tap_u16(left, center, right) };
        let lo = vmovl_u16(vget_low_u16(sum));
        let hi = vmovl_u16(vget_high_u16(sum));
        vst1q_u32(out.as_mut_ptr().add(x), lo);
        vst1q_u32(out.as_mut_ptr().add(x + 4), hi);
        x += 8;
    }
    while x < len.saturating_sub(1) {
        out[x] = u32::from(data[x - 1]) + 2 * u32::from(data[x]) + u32::from(data[x + 1]);
        x += 1;
    }
    if len > 1 {
        out[len - 1] = u32::from(data[len - 2]) + 3 * u32::from(data[len - 1]);
    }
}

unsafe fn downscale_2x2_u8_row_neon(row0: &[u8], row1: &[u8], dst: &mut [u8]) {
    let len = dst.len().min(row0.len() / 2).min(row1.len() / 2);
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let src_offset = x * 2;
        let top0 = unsafe { load_u8x16(row0, src_offset) };
        let top1 = unsafe { load_u8x16(row0, src_offset + 16) };
        let bottom0 = unsafe { load_u8x16(row1, src_offset) };
        let bottom1 = unsafe { load_u8x16(row1, src_offset + 16) };
        let lo = vaddq_u16(vpaddlq_u8(top0), vpaddlq_u8(bottom0));
        let hi = vaddq_u16(vpaddlq_u8(top1), vpaddlq_u8(bottom1));
        unsafe {
            store_u8x16(
                dst,
                x,
                vcombine_u8(vshrn_n_u16::<2>(lo), vshrn_n_u16::<2>(hi)),
            )
        };
        x += 16;
    }
    while x < len {
        let src_offset = x * 2;
        let sum = u16::from(row0[src_offset])
            + u16::from(row0[src_offset + 1])
            + u16::from(row1[src_offset])
            + u16::from(row1[src_offset + 1]);
        dst[x] = (sum >> 2) as u8;
        x += 1;
    }
}

#[inline]
unsafe fn horizontal_3tap_u16(
    left: core::arch::aarch64::uint8x8_t,
    center: core::arch::aarch64::uint8x8_t,
    right: core::arch::aarch64::uint8x8_t,
) -> uint16x8_t {
    vaddq_u16(
        vaddq_u16(vmovl_u8(left), vmovl_u8(right)),
        vaddq_u16(vmovl_u8(center), vmovl_u8(center)),
    )
}

#[inline]
unsafe fn nonzero_mask(value: uint8x16_t) -> uint8x16_t {
    vcgtq_u8(value, vdupq_n_u8(0))
}

#[inline]
#[allow(clippy::too_many_arguments)]
unsafe fn erode_3x3_masks(
    p0: uint8x16_t,
    p1: uint8x16_t,
    p2: uint8x16_t,
    c0: uint8x16_t,
    c1: uint8x16_t,
    c2: uint8x16_t,
    n0: uint8x16_t,
    n1: uint8x16_t,
    n2: uint8x16_t,
) -> uint8x16_t {
    let top = vandq_u8(
        unsafe { nonzero_mask(p0) },
        vandq_u8(unsafe { nonzero_mask(p1) }, unsafe { nonzero_mask(p2) }),
    );
    let mid = vandq_u8(
        unsafe { nonzero_mask(c0) },
        vandq_u8(unsafe { nonzero_mask(c1) }, unsafe { nonzero_mask(c2) }),
    );
    let bot = vandq_u8(
        unsafe { nonzero_mask(n0) },
        vandq_u8(unsafe { nonzero_mask(n1) }, unsafe { nonzero_mask(n2) }),
    );
    vandq_u8(top, vandq_u8(mid, bot))
}

unsafe fn first_nonzero_u8_neon(values: &[u8]) -> Option<usize> {
    let mut index = 0usize;
    while index + 16 <= values.len() {
        let chunk = unsafe { load_u8x16(values, index) };
        if unsafe { vmaxvq_u8(chunk) } != 0 {
            return values[index..index + 16]
                .iter()
                .position(|&value| value != 0)
                .map(|tail| index + tail);
        }
        index += 16;
    }
    values[index..]
        .iter()
        .position(|&value| value != 0)
        .map(|tail| index + tail)
}

unsafe fn last_nonzero_u8_neon(values: &[u8]) -> Option<usize> {
    let mut index = values.len();
    while index >= 16 {
        index -= 16;
        let chunk = unsafe { load_u8x16(values, index) };
        if unsafe { vmaxvq_u8(chunk) } != 0 {
            return values[index..index + 16]
                .iter()
                .rposition(|&value| value != 0)
                .map(|tail| index + tail);
        }
    }
    values[..index].iter().rposition(|&value| value != 0)
}

unsafe fn slice_has_nonzero_u8_neon(values: &[u8]) -> bool {
    let mut index = 0usize;
    while index + 16 <= values.len() {
        let chunk = unsafe { load_u8x16(values, index) };
        if unsafe { vmaxvq_u8(chunk) } != 0 {
            return true;
        }
        index += 16;
    }
    values[index..].iter().any(|&value| value != 0)
}

unsafe fn slice_has_zero_u8_neon(values: &[u8]) -> bool {
    let mut index = 0usize;
    while index + 16 <= values.len() {
        let chunk = unsafe { load_u8x16(values, index) };
        if unsafe { vminvq_u8(chunk) } == 0 {
            return true;
        }
        index += 16;
    }
    values[index..].contains(&0)
}
