use super::*;
use crate::edges::baseline::{gaussian_to_buffer, gaussian_to_buffer_luma_clamp};
use std::time::Instant;
impl DifferenceOfGaussians {
    pub fn new(config: DifferenceOfGaussiansConfig) -> Self {
        Self {
            config,
            luma: Vec::new(),
            small: Vec::new(),
            large: Vec::new(),
            gaussian_sums: Vec::new(),
            gaussian_vertical_sums: Vec::new(),
            small_horizontal_ring: Vec::new(),
            large_horizontal_ring: Vec::new(),
            small_ring_tags: Vec::new(),
            large_ring_tags: Vec::new(),
            packed_luma_ring: Vec::new(),
            packed_luma_tags: Vec::new(),
            metrics: CvMetricsState::new(CvOperationId::FilterDifferenceOfGaussians),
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
            + self.gaussian_vertical_sums.capacity() * std::mem::size_of::<u32>()
            + self.small_horizontal_ring.capacity() * std::mem::size_of::<u16>()
            + self.large_horizontal_ring.capacity() * std::mem::size_of::<u16>()
            + self.small_ring_tags.capacity() * std::mem::size_of::<usize>()
            + self.large_ring_tags.capacity() * std::mem::size_of::<usize>()
            + self.packed_luma_ring.capacity()
            + self.packed_luma_tags.capacity() * std::mem::size_of::<usize>()
    }

    pub fn retained_capacity_bytes(&self) -> usize {
        self.scratch_capacity_bytes()
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        DOG_PATHS
    }

    pub fn with_metrics_level(mut self, level: CvMetricsLevel) -> Self {
        self.set_metrics_level(level);
        self
    }

    pub fn with_path_policy(mut self, policy: CvPathPolicy) -> Self {
        self.set_path_policy(policy);
        self
    }

    pub fn apply(&mut self, args: FrameToFrameArgs<'_>) -> EidosResult<()> {
        let descriptor = args.src.descriptor();
        let output_format = args.dst.as_frame().descriptor().fourcc;
        let dimensions = CvDimensions {
            width: descriptor.width,
            height: descriptor.height,
        };
        let timer = self
            .metrics
            .begin(descriptor.fourcc, output_format, dimensions, None);
        validate_same_dimensions(args.src, args.dst.as_frame())?;
        validate_luma_dst(args.dst)?;
        validate_no_alias_if_required(args.src, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;
        if self.config.small_radius > self.config.large_radius {
            self.metrics.finish(timer);
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "DoG small radius must be less than or equal to large radius",
            });
        }
        let kernel = dog_kernel(descriptor.fourcc, output_format)?;
        let path = kernel.path_kind;
        if self.path_policy() == CvPathPolicy::RequireNative && !path.is_native() {
            self.metrics
                .reject_path_by_policy(CvPathPolicy::RequireNative, path);
            self.metrics.finish(timer);
            return Err(EidosError::OperationFailed {
                context: "eidos-filter::difference_of_gaussians".to_owned(),
                reason: "selected DoG path is not native".to_owned(),
            });
        }
        self.metrics.select_path(path);

        let luma_start = Instant::now();
        let src = luma_source(args.src, LumaPolicy::PreferNative)?;
        let rows = src.rows()?;
        self.metrics
            .record_stage_timing(1, luma_start.elapsed().as_nanos());
        let width = rows.width();
        let height = rows.len();
        if self.config.border == BorderMode::Clamp
            && self.config.small_radius == 1
            && self.config.large_radius == 2
        {
            let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
            let rows_start = Instant::now();
            let result = dog_1_2_clamp_ring(
                rows,
                &mut dst_rows,
                &mut self.small_horizontal_ring,
                &mut self.large_horizontal_ring,
                &mut self.small_ring_tags,
                &mut self.large_ring_tags,
                &mut self.packed_luma_ring,
                &mut self.packed_luma_tags,
            );
            self.metrics
                .record_stage_timing(2, rows_start.elapsed().as_nanos());
            if result.is_ok() {
                self.record_successful_metrics(kernel, descriptor.width, descriptor.height);
            }
            self.metrics.finish(timer);
            return result;
        }
        self.small.resize(width.saturating_mul(height), 0);
        self.large.resize(width.saturating_mul(height), 0);
        if self.config.border == BorderMode::Clamp {
            let materialize_start = Instant::now();
            self.luma.resize(width.saturating_mul(height), 0);
            materialize_luma(rows, width, height, &mut self.luma)?;
            self.metrics
                .record_stage_timing(2, materialize_start.elapsed().as_nanos());
            let small_start = Instant::now();
            gaussian_to_buffer_luma_clamp(
                self.config.small_radius,
                &self.luma,
                width,
                height,
                &mut self.small,
                &mut self.gaussian_sums,
                &mut self.gaussian_vertical_sums,
            );
            self.metrics
                .record_stage_timing(3, small_start.elapsed().as_nanos());
            let large_start = Instant::now();
            gaussian_to_buffer_luma_clamp(
                self.config.large_radius,
                &self.luma,
                width,
                height,
                &mut self.large,
                &mut self.gaussian_sums,
                &mut self.gaussian_vertical_sums,
            );
            self.metrics
                .record_stage_timing(4, large_start.elapsed().as_nanos());
        } else {
            let small_start = Instant::now();
            gaussian_to_buffer(
                self.config.small_radius,
                self.config.border,
                rows,
                width,
                height,
                &mut self.small,
                &mut self.gaussian_sums,
                &mut self.gaussian_vertical_sums,
            )?;
            self.metrics
                .record_stage_timing(3, small_start.elapsed().as_nanos());
            let large_start = Instant::now();
            gaussian_to_buffer(
                self.config.large_radius,
                self.config.border,
                rows,
                width,
                height,
                &mut self.large,
                &mut self.gaussian_sums,
                &mut self.gaussian_vertical_sums,
            )?;
            self.metrics
                .record_stage_timing(4, large_start.elapsed().as_nanos());
        }
        let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
        let combine_start = Instant::now();
        dst_rows.for_each_row_mut(|y, mut row| {
            for x in 0..width {
                let index = y * width + x;
                row.data()[x] = self.small[index].abs_diff(self.large[index]);
            }
        });
        self.metrics
            .record_stage_timing(5, combine_start.elapsed().as_nanos());
        self.record_successful_metrics(kernel, descriptor.width, descriptor.height);
        self.metrics.finish(timer);
        Ok(())
    }

    fn record_successful_metrics(&mut self, kernel: &LumaFilterKernel, width: u32, height: u32) {
        let pixels = u64::from(width) * u64::from(height);
        self.metrics.record_pixels(pixels, pixels);
        self.metrics.record_io_bytes(
            luma_filter_input_bytes(kernel.input_format, width, height),
            luma_filter_output_bytes(width, height),
        );
        self.metrics
            .record_scratch_high_water(self.scratch_capacity_bytes());
    }
}

impl CvInstrumentedOp for DifferenceOfGaussians {
    fn operation_id(&self) -> CvOperationId {
        CvOperationId::FilterDifferenceOfGaussians
    }

    fn supported_paths(&self) -> &'static [CvPathDeclaration] {
        Self::supported_paths()
    }

    fn metrics_level(&self) -> CvMetricsLevel {
        self.metrics.level()
    }

    fn set_metrics_level(&mut self, level: CvMetricsLevel) {
        self.metrics.set_level(level);
    }

    fn path_policy(&self) -> CvPathPolicy {
        self.metrics.path_policy()
    }

    fn set_path_policy(&mut self, policy: CvPathPolicy) {
        self.metrics.set_path_policy(policy);
    }

    fn metrics(&self) -> &CvOperationMetrics {
        self.metrics.metrics()
    }

    fn reset_metrics(&mut self) {
        self.metrics.reset();
    }
}

macro_rules! dog_kernels {
    ($(($input:expr, $path:expr, $reads:expr)),+ $(,)?) => {
        const DOG_KERNELS: &[LumaFilterKernel] = &[
            $(
                LumaFilterKernel {
                    input_format: $input,
                    path_kind: $path,
                    input_reads_per_pixel: $reads,
                },
            )+
        ];

        const DOG_PATHS: &[CvPathDeclaration] = &[
            $(
                luma_filter_path(CvOperationId::FilterDifferenceOfGaussians, $input, FourCc::R8, $path, $reads),
                luma_filter_path(CvOperationId::FilterDifferenceOfGaussians, $input, FourCc::GREY, $path, $reads),
            )+
        ];
    };
}

dog_kernels! {
    (FourCc::R8, CvPathKind::Native, 1),
    (FourCc::GREY, CvPathKind::Native, 1),
    (FourCc::NV12, CvPathKind::Native, 1),
    (FourCc::YUYV, CvPathKind::DerivedLuma, 2),
    (FourCc::RG24, CvPathKind::DerivedLuma, 3),
    (FourCc::RGB3, CvPathKind::DerivedLuma, 3),
    (FourCc::BGR3, CvPathKind::DerivedLuma, 3),
    (FourCc::BG24, CvPathKind::DerivedLuma, 3),
    (FourCc::RGBA, CvPathKind::DerivedLuma, 4),
    (FourCc::BGRA, CvPathKind::DerivedLuma, 4),
}

fn dog_kernel(
    input_format: FourCc,
    output_format: FourCc,
) -> EidosResult<&'static LumaFilterKernel> {
    if !matches!(output_format, FourCc::R8 | FourCc::GREY) {
        return Err(EidosError::UnsupportedFormat {
            fourcc: output_format,
        });
    }
    DOG_KERNELS
        .iter()
        .find(|kernel| kernel.input_format == input_format)
        .ok_or(EidosError::UnsupportedFormat {
            fourcc: input_format,
        })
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

    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    let mut x = super::neon::dog_combine_1_2_clamp_row(s0, s1, s2, l0, l1, l2, l3, l4, dst);
    #[cfg(all(
        not(all(feature = "neon", target_arch = "aarch64")),
        feature = "x86",
        any(target_arch = "x86", target_arch = "x86_64")
    ))]
    let mut x = super::x86::dog_combine_1_2_clamp_row(s0, s1, s2, l0, l1, l2, l3, l4, dst);
    #[cfg(not(any(
        all(feature = "neon", target_arch = "aarch64"),
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
    )))]
    let mut x = 0usize;
    while x < width {
        let small = (s0[x] + 2 * s1[x] + s2[x] + 8) >> 4;
        let large = (l0[x] + 4 * l1[x] + 6 * l2[x] + 4 * l3[x] + l4[x] + 128) >> 8;
        dst[x] = small.abs_diff(large) as u8;
        x += 1;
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
        eidos_frame::packed_luma_row(channels, width, row, out);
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
        eidos_frame::luma_strided_row(2, width, row, out);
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
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        let row_len = width.min(row.len());
        let radius1_len = width.min(radius1.len());
        let radius2_len = width.min(radius2.len());
        if super::neon::horizontal_rows_u8_radius1_radius2(
            &row[..row_len],
            &mut radius1[..radius1_len],
            &mut radius2[..radius2_len],
        ) {
            return;
        }
    }
    #[cfg(all(
        not(all(feature = "neon", target_arch = "aarch64")),
        feature = "x86",
        any(target_arch = "x86", target_arch = "x86_64")
    ))]
    {
        let row_len = width.min(row.len());
        let radius1_len = width.min(radius1.len());
        let radius2_len = width.min(radius2.len());
        if super::x86::horizontal_rows_u8_radius1_radius2(
            &row[..row_len],
            &mut radius1[..radius1_len],
            &mut radius2[..radius2_len],
        ) {
            return;
        }
    }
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
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        let row_len = width.min(row.len());
        let out_len = width.min(out.len());
        if super::neon::horizontal_row_u8_radius2(&row[..row_len], &mut out[..out_len]) {
            return;
        }
    }
    #[cfg(all(
        not(all(feature = "neon", target_arch = "aarch64")),
        feature = "x86",
        any(target_arch = "x86", target_arch = "x86_64")
    ))]
    {
        let row_len = width.min(row.len());
        let out_len = width.min(out.len());
        if super::x86::horizontal_row_u8_radius2(&row[..row_len], &mut out[..out_len]) {
            return;
        }
    }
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
                eidos_frame::luma_strided_row(2, width, row.data(), out);
            }
            LumaSourceKind::PackedColor(channels) => {
                eidos_frame::packed_luma_row(channels, width, row.data(), out);
            }
        }
    }
    Ok(())
}
