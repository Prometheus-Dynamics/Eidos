use super::*;
use crate::edges::kernels::{gaussian_to_buffer, gaussian_to_buffer_luma_clamp};
impl DifferenceOfGaussians {
    pub fn new(config: DifferenceOfGaussiansConfig) -> Self {
        Self {
            config,
            luma: Vec::new(),
            small: Vec::new(),
            large: Vec::new(),
            gaussian_sums: Vec::new(),
            small_horizontal_ring: Vec::new(),
            large_horizontal_ring: Vec::new(),
            small_ring_tags: Vec::new(),
            large_ring_tags: Vec::new(),
            packed_luma_ring: Vec::new(),
            packed_luma_tags: Vec::new(),
        }
    }

    pub fn config(&self) -> DifferenceOfGaussiansConfig {
        self.config
    }

    pub fn scratch_capacity_pixels(&self) -> usize {
        self.small.capacity().min(self.large.capacity())
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.luma.capacity()
            + self.small.capacity()
            + self.large.capacity()
            + self.gaussian_sums.capacity() * std::mem::size_of::<u32>()
            + self.small_horizontal_ring.capacity() * std::mem::size_of::<u16>()
            + self.large_horizontal_ring.capacity() * std::mem::size_of::<u16>()
            + self.small_ring_tags.capacity() * std::mem::size_of::<usize>()
            + self.large_ring_tags.capacity() * std::mem::size_of::<usize>()
            + self.packed_luma_ring.capacity()
            + self.packed_luma_tags.capacity() * std::mem::size_of::<usize>()
    }

    pub fn apply(&mut self, args: FrameToFrameArgs<'_>) -> EidosResult<()> {
        validate_same_dimensions(args.src, args.dst.as_frame())?;
        validate_luma_dst(args.dst)?;
        validate_no_alias_if_required(args.src, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;
        if self.config.small_radius > self.config.large_radius {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "DoG small radius must be less than or equal to large radius",
            });
        }
        let src = luma_source(args.src, LumaPolicy::PreferNative)?;
        let rows = src.rows()?;
        let width = rows.width();
        let height = rows.len();
        if self.config.border == BorderMode::Clamp
            && self.config.small_radius == 1
            && self.config.large_radius == 2
        {
            let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
            return dog_1_2_clamp_ring(
                rows,
                &mut dst_rows,
                &mut self.small_horizontal_ring,
                &mut self.large_horizontal_ring,
                &mut self.small_ring_tags,
                &mut self.large_ring_tags,
                &mut self.packed_luma_ring,
                &mut self.packed_luma_tags,
            );
        }
        self.small.resize(width.saturating_mul(height), 0);
        self.large.resize(width.saturating_mul(height), 0);
        if self.config.border == BorderMode::Clamp {
            self.luma.resize(width.saturating_mul(height), 0);
            materialize_luma(rows, width, height, &mut self.luma)?;
            gaussian_to_buffer_luma_clamp(
                self.config.small_radius,
                &self.luma,
                width,
                height,
                &mut self.small,
                &mut self.gaussian_sums,
            );
            gaussian_to_buffer_luma_clamp(
                self.config.large_radius,
                &self.luma,
                width,
                height,
                &mut self.large,
                &mut self.gaussian_sums,
            );
        } else {
            gaussian_to_buffer(
                self.config.small_radius,
                self.config.border,
                rows,
                width,
                height,
                &mut self.small,
                &mut self.gaussian_sums,
            )?;
            gaussian_to_buffer(
                self.config.large_radius,
                self.config.border,
                rows,
                width,
                height,
                &mut self.large,
                &mut self.gaussian_sums,
            )?;
        }
        let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
        dst_rows.for_each_row_mut(|y, mut row| {
            for x in 0..width {
                let index = y * width + x;
                row.data()[x] = self.small[index].abs_diff(self.large[index]);
            }
        });
        Ok(())
    }
}

fn dog_1_2_clamp_ring(
    rows: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    small_ring: &mut Vec<u16>,
    large_ring: &mut Vec<u16>,
    small_tags: &mut Vec<usize>,
    large_tags: &mut Vec<usize>,
    packed_luma_ring: &mut Vec<u8>,
    packed_luma_tags: &mut Vec<usize>,
) -> EidosResult<()> {
    const SMALL_WEIGHTS: [u32; 3] = [1, 2, 1];
    const LARGE_WEIGHTS: [u32; 5] = [1, 4, 6, 4, 1];

    let width = rows.width();
    let height = rows.len();
    small_ring.resize(width.saturating_mul(SMALL_WEIGHTS.len()), 0);
    large_ring.resize(width.saturating_mul(LARGE_WEIGHTS.len()), 0);
    small_tags.clear();
    small_tags.resize(SMALL_WEIGHTS.len(), usize::MAX);
    large_tags.clear();
    large_tags.resize(LARGE_WEIGHTS.len(), usize::MAX);
    if matches!(
        rows.kind(),
        LumaSourceKind::Yuyv | LumaSourceKind::PackedColor(_)
    ) {
        packed_luma_ring.resize(width.saturating_mul(LARGE_WEIGHTS.len()), 0);
        packed_luma_tags.clear();
        packed_luma_tags.resize(LARGE_WEIGHTS.len(), usize::MAX);
    }

    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        match dog_rows_equal_radius2(rows, width, y, height) {
            Ok(true) => {
                if let Err(err) = ensure_horizontal_rows_1_2(
                    rows,
                    width,
                    y,
                    small_ring,
                    small_tags,
                    large_ring,
                    large_tags,
                    packed_luma_ring,
                    packed_luma_tags,
                ) {
                    result = Err(err);
                    return;
                }
                let small = &small_ring[(y % 3) * width..(y % 3 + 1) * width];
                let large = &large_ring[(y % 5) * width..(y % 5 + 1) * width];
                dog_combine_1_2_equal_rows(width, small, large, dst_row.data());
                return;
            }
            Ok(false) => {}
            Err(err) => {
                result = Err(err);
                return;
            }
        }
        let small_start = y.saturating_sub(1);
        let small_end = (y + 1).min(height.saturating_sub(1));
        for yy in y.saturating_sub(2)..=(y + 2).min(height.saturating_sub(1)) {
            let err = if (small_start..=small_end).contains(&yy) {
                ensure_horizontal_rows_1_2(
                    rows,
                    width,
                    yy,
                    small_ring,
                    small_tags,
                    large_ring,
                    large_tags,
                    packed_luma_ring,
                    packed_luma_tags,
                )
            } else {
                ensure_horizontal_row(
                    rows,
                    width,
                    yy,
                    2,
                    large_ring,
                    large_tags,
                    packed_luma_ring,
                    packed_luma_tags,
                )
            };
            if let Err(err) = err {
                result = Err(err);
                return;
            }
        }

        dog_combine_1_2_clamp_row(y, height, width, small_ring, large_ring, dst_row.data());
    });
    result
}

fn dog_rows_equal_radius2(
    rows: LumaRows<'_>,
    width: usize,
    y: usize,
    height: usize,
) -> EidosResult<bool> {
    if width == 0 || height == 0 {
        return Ok(true);
    }
    let y0 = y.saturating_sub(2);
    let y1 = y.saturating_sub(1);
    let y2 = y;
    let y3 = (y + 1).min(height - 1);
    let y4 = (y + 2).min(height - 1);
    let center = rows.row(y2)?;
    let center_data = center.data();
    let cmp_len = match center.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => width,
        LumaSourceKind::Yuyv => width.saturating_mul(2),
        LumaSourceKind::PackedColor(channels) => width.saturating_mul(channels.bytes_per_pixel()),
    };
    for yy in [y0, y1, y3, y4] {
        let row = rows.row(yy)?;
        if row.kind() != center.kind() || row.data()[..cmp_len] != center_data[..cmp_len] {
            return Ok(false);
        }
    }
    Ok(true)
}

fn dog_combine_1_2_equal_rows(width: usize, small: &[u16], large: &[u16], dst: &mut [u8]) {
    for x in 0..width {
        let small = (4 * small[x] + 8) >> 4;
        let large = (16 * large[x] + 128) >> 8;
        dst[x] = small.abs_diff(large) as u8;
    }
}

fn dog_combine_1_2_clamp_row(
    y: usize,
    height: usize,
    width: usize,
    small_ring: &[u16],
    large_ring: &[u16],
    dst: &mut [u8],
) {
    let sy0 = y.saturating_sub(1);
    let sy1 = y;
    let sy2 = (y + 1).min(height.saturating_sub(1));
    let ly0 = y.saturating_sub(2);
    let ly1 = y.saturating_sub(1);
    let ly2 = y;
    let ly3 = (y + 1).min(height.saturating_sub(1));
    let ly4 = (y + 2).min(height.saturating_sub(1));

    let s0 = &small_ring[(sy0 % 3) * width..(sy0 % 3 + 1) * width];
    let s1 = &small_ring[(sy1 % 3) * width..(sy1 % 3 + 1) * width];
    let s2 = &small_ring[(sy2 % 3) * width..(sy2 % 3 + 1) * width];
    let l0 = &large_ring[(ly0 % 5) * width..(ly0 % 5 + 1) * width];
    let l1 = &large_ring[(ly1 % 5) * width..(ly1 % 5 + 1) * width];
    let l2 = &large_ring[(ly2 % 5) * width..(ly2 % 5 + 1) * width];
    let l3 = &large_ring[(ly3 % 5) * width..(ly3 % 5 + 1) * width];
    let l4 = &large_ring[(ly4 % 5) * width..(ly4 % 5 + 1) * width];

    for x in 0..width {
        let small = (s0[x] + 2 * s1[x] + s2[x] + 8) >> 4;
        let large = (l0[x] + 4 * l1[x] + 6 * l2[x] + 4 * l3[x] + l4[x] + 128) >> 8;
        dst[x] = small.abs_diff(large) as u8;
    }
}

fn ensure_horizontal_rows_1_2(
    rows: LumaRows<'_>,
    width: usize,
    y: usize,
    small_ring: &mut [u16],
    small_tags: &mut [usize],
    large_ring: &mut [u16],
    large_tags: &mut [usize],
    packed_luma_ring: &mut [u8],
    packed_luma_tags: &mut [usize],
) -> EidosResult<()> {
    let small_slot = y % small_tags.len();
    let large_slot = y % large_tags.len();
    let needs_small = small_tags[small_slot] != y;
    let needs_large = large_tags[large_slot] != y;
    if !needs_small && !needs_large {
        return Ok(());
    }

    let row = rows.row(y)?;
    let small_out = &mut small_ring[small_slot * width..(small_slot + 1) * width];
    let large_out = &mut large_ring[large_slot * width..(large_slot + 1) * width];
    match row.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            horizontal_rows_u8_radius1_radius2(row.data(), width, small_out, large_out);
        }
        LumaSourceKind::Yuyv => {
            let luma_row =
                ensure_yuyv_luma_row(row.data(), width, y, packed_luma_ring, packed_luma_tags);
            horizontal_rows_u8_radius1_radius2(luma_row, width, small_out, large_out);
        }
        LumaSourceKind::PackedColor(channels) => {
            let luma_row = ensure_packed_luma_row(
                row.data(),
                channels,
                width,
                y,
                packed_luma_ring,
                packed_luma_tags,
            );
            horizontal_rows_u8_radius1_radius2(luma_row, width, small_out, large_out);
        }
    }
    small_tags[small_slot] = y;
    large_tags[large_slot] = y;
    Ok(())
}

fn ensure_horizontal_row(
    rows: LumaRows<'_>,
    width: usize,
    y: usize,
    radius: usize,
    ring: &mut [u16],
    tags: &mut [usize],
    packed_luma_ring: &mut [u8],
    packed_luma_tags: &mut [usize],
) -> EidosResult<()> {
    let slot = y % tags.len();
    if tags[slot] == y {
        return Ok(());
    }
    let row = rows.row(y)?;
    let out = &mut ring[slot * width..(slot + 1) * width];
    match row.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            horizontal_row_u8(row.data(), width, radius, out);
        }
        LumaSourceKind::Yuyv => {
            let luma_row =
                ensure_yuyv_luma_row(row.data(), width, y, packed_luma_ring, packed_luma_tags);
            horizontal_row_u8(luma_row, width, radius, out);
        }
        LumaSourceKind::PackedColor(channels) => {
            let luma_row = ensure_packed_luma_row(
                row.data(),
                channels,
                width,
                y,
                packed_luma_ring,
                packed_luma_tags,
            );
            horizontal_row_u8(luma_row, width, radius, out);
        }
    }
    tags[slot] = y;
    Ok(())
}

fn ensure_packed_luma_row<'a>(
    row: &[u8],
    channels: eidos_frame::PackedChannels,
    width: usize,
    y: usize,
    packed_luma_ring: &'a mut [u8],
    packed_luma_tags: &mut [usize],
) -> &'a [u8] {
    let slot = y % packed_luma_tags.len();
    let out = &mut packed_luma_ring[slot * width..(slot + 1) * width];
    if packed_luma_tags[slot] != y {
        let bpp = channels.bytes_per_pixel();
        let offsets = packed_rgb_offsets(channels);
        for (dst, pixel) in out.iter_mut().zip(row.chunks_exact(bpp)) {
            *dst = packed_luma_fast(pixel, offsets);
        }
        packed_luma_tags[slot] = y;
    }
    out
}

fn ensure_yuyv_luma_row<'a>(
    row: &[u8],
    width: usize,
    y: usize,
    luma_ring: &'a mut [u8],
    luma_tags: &mut [usize],
) -> &'a [u8] {
    let slot = y % luma_tags.len();
    let out = &mut luma_ring[slot * width..(slot + 1) * width];
    if luma_tags[slot] != y {
        for (dst, pixel) in out.iter_mut().zip(row.chunks_exact(2)) {
            *dst = pixel[0];
        }
        luma_tags[slot] = y;
    }
    out
}

fn horizontal_row_u8(row: &[u8], width: usize, radius: usize, out: &mut [u16]) {
    match radius {
        1 => horizontal_row_u8_radius1(row, width, out),
        2 => horizontal_row_u8_radius2(row, width, out),
        _ => {}
    }
}

fn horizontal_rows_u8_radius1_radius2(
    row: &[u8],
    width: usize,
    radius1: &mut [u16],
    radius2: &mut [u16],
) {
    if width == 0 {
        return;
    }
    if width == 1 {
        let value = u16::from(row[0]);
        radius1[0] = 4 * value;
        radius2[0] = 16 * value;
        return;
    }
    if width == 2 {
        let left = u16::from(row[0]);
        let right = u16::from(row[1]);
        radius1[0] = 3 * left + right;
        radius1[1] = left + 3 * right;
        radius2[0] = 11 * left + 5 * right;
        radius2[1] = 5 * left + 11 * right;
        return;
    }
    radius1[0] = 3 * u16::from(row[0]) + u16::from(row[1]);
    radius2[0] = 11 * u16::from(row[0]) + 4 * u16::from(row[1]) + u16::from(row[2]);
    radius1[1] = u16::from(row[0]) + 2 * u16::from(row[1]) + u16::from(row[2]);
    radius2[1] = 5 * u16::from(row[0])
        + 6 * u16::from(row[1])
        + 4 * u16::from(row[2])
        + u16::from(row[3.min(width - 1)]);
    for x in 2..width - 2 {
        radius1[x] = u16::from(row[x - 1]) + 2 * u16::from(row[x]) + u16::from(row[x + 1]);
        radius2[x] = u16::from(row[x - 2])
            + 4 * u16::from(row[x - 1])
            + 6 * u16::from(row[x])
            + 4 * u16::from(row[x + 1])
            + u16::from(row[x + 2]);
    }
    let penultimate = width - 2;
    radius1[penultimate] = u16::from(row[penultimate - 1])
        + 2 * u16::from(row[penultimate])
        + u16::from(row[penultimate + 1]);
    radius2[penultimate] = u16::from(row[width.saturating_sub(4)])
        + 4 * u16::from(row[width - 3])
        + 6 * u16::from(row[width - 2])
        + 5 * u16::from(row[width - 1]);
    radius1[width - 1] = u16::from(row[width - 2]) + 3 * u16::from(row[width - 1]);
    radius2[width - 1] =
        u16::from(row[width - 3]) + 4 * u16::from(row[width - 2]) + 11 * u16::from(row[width - 1]);
}

fn horizontal_row_u8_radius1(row: &[u8], width: usize, out: &mut [u16]) {
    if width == 0 {
        return;
    }
    if width == 1 {
        out[0] = 4 * u16::from(row[0]);
        return;
    }
    out[0] = 3 * u16::from(row[0]) + u16::from(row[1]);
    for x in 1..width - 1 {
        out[x] = u16::from(row[x - 1]) + 2 * u16::from(row[x]) + u16::from(row[x + 1]);
    }
    out[width - 1] = u16::from(row[width - 2]) + 3 * u16::from(row[width - 1]);
}

fn horizontal_row_u8_radius2(row: &[u8], width: usize, out: &mut [u16]) {
    if width == 0 {
        return;
    }
    if width == 1 {
        out[0] = 16 * u16::from(row[0]);
        return;
    }
    if width == 2 {
        out[0] = 11 * u16::from(row[0]) + 5 * u16::from(row[1]);
        out[1] = 5 * u16::from(row[0]) + 11 * u16::from(row[1]);
        return;
    }
    out[0] = 11 * u16::from(row[0]) + 4 * u16::from(row[1]) + u16::from(row[2]);
    out[1] = 5 * u16::from(row[0])
        + 6 * u16::from(row[1])
        + 4 * u16::from(row[2])
        + u16::from(row[3.min(width - 1)]);
    for x in 2..width - 2 {
        out[x] = u16::from(row[x - 2])
            + 4 * u16::from(row[x - 1])
            + 6 * u16::from(row[x])
            + 4 * u16::from(row[x + 1])
            + u16::from(row[x + 2]);
    }
    out[width - 2] = u16::from(row[width.saturating_sub(4)])
        + 4 * u16::from(row[width - 3])
        + 6 * u16::from(row[width - 2])
        + 5 * u16::from(row[width - 1]);
    out[width - 1] =
        u16::from(row[width - 3]) + 4 * u16::from(row[width - 2]) + 11 * u16::from(row[width - 1]);
}

#[inline]
fn packed_rgb_offsets(channels: eidos_frame::PackedChannels) -> (usize, usize, usize) {
    match channels {
        eidos_frame::PackedChannels::Rgb | eidos_frame::PackedChannels::Rgba => (0, 1, 2),
        eidos_frame::PackedChannels::Bgr | eidos_frame::PackedChannels::Bgra => (2, 1, 0),
    }
}

#[inline]
fn packed_luma_fast(pixel: &[u8], offsets: (usize, usize, usize)) -> u8 {
    let r = pixel[offsets.0] as usize;
    let g = pixel[offsets.1] as usize;
    let b = pixel[offsets.2] as usize;
    ((LUMA_R[r] + LUMA_G[g] + LUMA_B[b]) >> 8) as u8
}

const LUMA_R: [u16; 256] = weighted_luma_table(77);
const LUMA_G: [u16; 256] = weighted_luma_table(150);
const LUMA_B: [u16; 256] = weighted_luma_table(29);

const fn weighted_luma_table(weight: u16) -> [u16; 256] {
    let mut table = [0u16; 256];
    let mut index = 0usize;
    while index < 256 {
        table[index] = weight * index as u16;
        index += 1;
    }
    table
}

fn materialize_luma(
    rows: LumaRows<'_>,
    width: usize,
    height: usize,
    dst: &mut [u8],
) -> EidosResult<()> {
    for y in 0..height {
        let row = rows.row(y)?;
        let out = &mut dst[y * width..(y + 1) * width];
        match row.kind() {
            LumaSourceKind::Native | LumaSourceKind::Nv12 => {
                out.copy_from_slice(&row.data()[..width]);
            }
            LumaSourceKind::Yuyv => {
                for (dst, pixel) in out.iter_mut().zip(row.data().chunks_exact(2)) {
                    *dst = pixel[0];
                }
            }
            LumaSourceKind::PackedColor(channels) => {
                let bpp = channels.bytes_per_pixel();
                for (dst, pixel) in out.iter_mut().zip(row.data().chunks_exact(bpp)) {
                    *dst = packed_luma(pixel, channels);
                }
            }
        }
    }
    Ok(())
}
