use super::*;
use crate::edges::baseline::{gaussian_to_buffer, gaussian_to_buffer_luma_clamp};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::time::Instant;
#[cfg(feature = "rayon")]
use rayon::prelude::*;

#[cfg(all(
    feature = "simd",
    not(any(
        all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        ),
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
    ))
))]
mod vector;
#[cfg(all(
    feature = "simd",
    not(any(
        all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        ),
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
    ))
))]
use vector::horizontal_interior;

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
            kernel: Vec::new(),
            small_exact: Default::default(),
            large_exact: Default::default(),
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
            + self.gaussian_sums.capacity() * core::mem::size_of::<u32>()
            + self.gaussian_vertical_sums.capacity() * core::mem::size_of::<u32>()
            + self.small_horizontal_ring.capacity() * core::mem::size_of::<DogSum>()
            + self.large_horizontal_ring.capacity() * core::mem::size_of::<DogSum>()
            + self.small_ring_tags.capacity() * core::mem::size_of::<usize>()
            + self.large_ring_tags.capacity() * core::mem::size_of::<usize>()
            + self.packed_luma_ring.capacity()
            + self.packed_luma_tags.capacity() * core::mem::size_of::<usize>()
            + self.small_exact.capacity_bytes()
            + self.large_exact.capacity_bytes()
    }

    pub fn retained_capacity_bytes(&self) -> usize {
        self.scratch_capacity_bytes()
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        DOG_PATHS
    }

    pub fn apply(&mut self, args: FrameToFrameArgs<'_>) -> EidosResult<()> {
        let descriptor = args.src.descriptor();
        let output_format = args.dst.as_frame().descriptor().fourcc;
        let dimensions = CvDimensions::from(&descriptor);
        let timer = self
            .metrics
            .begin(descriptor.fourcc, output_format, dimensions, None);
        validate_same_dimensions_ref(args.src, args.dst.as_frame())?;
        validate_luma_dst(args.dst)?;
        validate_no_alias_if_required_ref(args.src, args.dst.as_frame())?;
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
        let src = luma_source_ref(args.src, LumaPolicy::PreferNative)?;
        let rows = src.rows()?;
        self.metrics
            .record_stage_timing(1, luma_start.elapsed().as_nanos());
        let width = rows.width();
        let height = rows.len();
        let fast_1_2 = self.config.border == BorderMode::Clamp
            && self.config.small_radius == 1
            && self.config.large_radius == 2;
        let hint = dog_work_hint(rows.kind());
        let scale_fast_path = fast_1_2
            && row_execution::auto_prefers_rayon_with_hint(
                height,
                width.saturating_mul(height),
                hint,
            );
        #[cfg(not(feature = "rayon"))]
        let _ = scale_fast_path;
        #[cfg(feature = "rayon")]
        if fast_1_2 && scale_fast_path {
            let rows_start = Instant::now();
            let (execution, backend) = crate::backend::tally_route(
                dog_ring_backend(width),
                u64::from(descriptor.width) * u64::from(descriptor.height),
                || {
                    dog_1_2_clamp_parallel(
                        &rows,
                        args.dst.as_frame_mut(),
                        &mut self.small_horizontal_ring,
                        &mut self.large_horizontal_ring,
                        &mut self.luma,
                    )
                },
            );
            let execution = execution?;
            self.small_ring_tags.clear();
            self.large_ring_tags.clear();
            self.packed_luma_ring.clear();
            self.packed_luma_tags.clear();
            self.metrics
                .record_stage_timing(2, rows_start.elapsed().as_nanos());
            self.record_successful_metrics(
                kernel,
                descriptor.width,
                descriptor.height,
                backend,
                Some(execution),
            );
            self.metrics.finish(timer);
            return Ok(());
        }
        if fast_1_2 {
            let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
            let rows_start = Instant::now();
            let (result, backend) = crate::backend::tally_route(
                dog_ring_backend(width),
                u64::from(descriptor.width) * u64::from(descriptor.height),
                || {
                    dog_1_2_clamp_ring(
                        &rows,
                        &mut dst_rows,
                        &mut self.small_horizontal_ring,
                        &mut self.large_horizontal_ring,
                        &mut self.small_ring_tags,
                        &mut self.large_ring_tags,
                        &mut self.packed_luma_ring,
                        &mut self.packed_luma_tags,
                    )
                },
            );
            self.metrics
                .record_stage_timing(2, rows_start.elapsed().as_nanos());
            if result.is_ok() {
                self.record_successful_metrics(
                    kernel,
                    descriptor.width,
                    descriptor.height,
                    backend,
                    None,
                );
            }
            self.metrics.finish(timer);
            return result;
        }
        self.small.resize(width.saturating_mul(height), 0);
        self.large.resize(width.saturating_mul(height), 0);
        // The tight-plane Clamp route sums in u32, exact up to radius 6; a
        // longer radius takes the exact Gaussian inside `gaussian_to_buffer`.
        let u32_max = crate::blur::baseline::GAUSSIAN_U32_MAX_RADIUS;
        let clamp = self.config.border == BorderMode::Clamp;
        let small_tight = clamp && self.config.small_radius <= u32_max;
        let large_tight = clamp && self.config.large_radius <= u32_max;
        if small_tight || large_tight {
            let materialize_start = Instant::now();
            self.luma.resize(width.saturating_mul(height), 0);
            materialize_luma(&rows, width, height, &mut self.luma)?;
            self.metrics
                .record_stage_timing(2, materialize_start.elapsed().as_nanos());
        }
        let small_start = Instant::now();
        if small_tight {
            gaussian_to_buffer_luma_clamp(
                self.config.small_radius,
                &self.luma,
                width,
                height,
                &mut self.small,
                &mut self.gaussian_sums,
                &mut self.gaussian_vertical_sums,
                &mut self.kernel,
            );
        } else {
            gaussian_to_buffer(
                self.config.small_radius,
                self.config.border,
                &rows,
                width,
                height,
                &mut self.small,
                &mut self.gaussian_sums,
                &mut self.gaussian_vertical_sums,
                &mut self.kernel,
                &mut self.small_exact,
            )?;
        }
        self.metrics
            .record_stage_timing(3, small_start.elapsed().as_nanos());
        let large_start = Instant::now();
        if large_tight {
            gaussian_to_buffer_luma_clamp(
                self.config.large_radius,
                &self.luma,
                width,
                height,
                &mut self.large,
                &mut self.gaussian_sums,
                &mut self.gaussian_vertical_sums,
                &mut self.kernel,
            );
        } else {
            gaussian_to_buffer(
                self.config.large_radius,
                self.config.border,
                &rows,
                width,
                height,
                &mut self.large,
                &mut self.gaussian_sums,
                &mut self.gaussian_vertical_sums,
                &mut self.kernel,
                &mut self.large_exact,
            )?;
        }
        self.metrics
            .record_stage_timing(4, large_start.elapsed().as_nanos());
        let combine_start = Instant::now();
        let small = self.small.as_slice();
        let large = self.large.as_slice();
        let execution =
            row_execution::for_each_visible_row_mut(args.dst.as_frame_mut(), 0, |y, row| {
                let start = y * width;
                let end = start + width;
                eidos_frame::abs_diff_u8_row(width, &small[start..end], &large[start..end], row)?;
                eidos_frame::backend_tally::note(dog_absdiff_backend(width), width);
                Ok(())
            })?;
        self.metrics
            .record_stage_timing(5, combine_start.elapsed().as_nanos());
        self.record_successful_metrics(
            kernel,
            descriptor.width,
            descriptor.height,
            dog_absdiff_backend(width),
            Some(execution),
        );
        self.metrics.finish(timer);
        Ok(())
    }

    fn record_successful_metrics(
        &mut self,
        kernel: &LumaFilterKernel,
        width: u32,
        height: u32,
        backend: CvBackendKind,
        execution: Option<row_execution::RowExecutionReport>,
    ) {
        self.metrics.select_backend(backend);
        self.metrics.select_parallelism(
            if execution.is_some_and(|report| report.used_rayon()) {
                CvParallelismKind::Rayon
            } else {
                CvParallelismKind::Serial
            },
            execution.map_or(1, |report| report.worker_threads()),
        );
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

eidos_core::impl_cv_instrumented_op!(
    DifferenceOfGaussians,
    CvOperationId::FilterDifferenceOfGaussians
);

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
        .find(|kernel| kernel.input_format == eidos_frame::luma_layout_twin(input_format))
        .ok_or(EidosError::UnsupportedFormat {
            fourcc: input_format,
        })
}

/// Label of the hand-written x86 and NEON ring kernels, which do not note
/// their rows; vector-layer builds note theirs and fall back to this.
fn dog_ring_backend(width: usize) -> CvBackendKind {
    #[cfg(not(any(
        all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        ),
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
    )))]
    let _ = width;
    #[cfg(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))]
    if width >= 8 {
        return eidos_frame::NEON_BACKEND;
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        let features = eidos_core::detected_x86_features();
        if width >= 16 && features.supports(eidos_core::X86Feature::Avx2) {
            return CvBackendKind::X86Avx2;
        }
        if width >= 8
            && !features.supports(eidos_core::X86Feature::Avx2)
            && features.supports(eidos_core::X86Feature::Sse2)
        {
            return CvBackendKind::X86Sse2;
        }
    }
    CvBackendKind::ScalarSpecialized
}

fn dog_absdiff_backend(width: usize) -> CvBackendKind {
    if width < 16 {
        return CvBackendKind::ScalarSpecialized;
    }
    dog_absdiff_vector_backend()
}

#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
fn dog_absdiff_vector_backend() -> CvBackendKind {
    eidos_frame::NEON_BACKEND
}

#[cfg(all(
    not(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    )),
    feature = "x86",
    any(target_arch = "x86", target_arch = "x86_64")
))]
fn dog_absdiff_vector_backend() -> CvBackendKind {
    if eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        CvBackendKind::X86Sse2
    } else {
        CvBackendKind::ScalarSpecialized
    }
}

#[cfg(not(any(
    all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ),
    all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
)))]
fn dog_absdiff_vector_backend() -> CvBackendKind {
    #[cfg(feature = "simd")]
    if eidos_frame::row_kernels::simd::is_preferred_u8_backend() {
        return CvBackendKind::PortableSimd;
    }
    CvBackendKind::ScalarSpecialized
}

fn dog_1_2_clamp_ring(
    rows: &LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    small_ring: &mut Vec<DogSum>,
    large_ring: &mut Vec<DogSum>,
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
        LumaSourceKind::Yuyv | LumaSourceKind::Uyvy | LumaSourceKind::PackedColor(_)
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

#[cfg(feature = "rayon")]
fn dog_1_2_clamp_parallel(
    rows: &LumaRows<'_>,
    dst: &mut eidos_core::FrameLease,
    small_horizontal: &mut Vec<DogSum>,
    large_horizontal: &mut Vec<DogSum>,
    luma: &mut Vec<u8>,
) -> EidosResult<row_execution::RowExecutionReport> {
    let width = rows.width();
    let height = rows.len();
    let scratch_len = width
        .checked_mul(height)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "parallel DoG horizontal scratch size overflowed",
        })?;
    small_horizontal.resize(scratch_len, 0);
    large_horizontal.resize(scratch_len, 0);

    // Derived luma is decoded once into the op-owned plane.
    let derived = !matches!(rows.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12);
    if derived {
        luma.resize(scratch_len, 0);
        luma.par_chunks_mut(width)
            .take(height)
            .enumerate()
            .try_for_each(|(y, out)| rows.row(y)?.copy_luma_to(out).map(|_| ()))?;
    } else {
        luma.clear();
    }
    let materialized = luma.as_slice();
    small_horizontal
        .par_chunks_mut(width)
        .zip(large_horizontal.par_chunks_mut(width))
        .enumerate()
        .try_for_each(|(y, (small, large))| {
            let source = if derived {
                &materialized[y * width..(y + 1) * width]
            } else {
                let row = rows.row(y)?;
                row.data()
            };
            horizontal_rows_u8_radius1_radius2(source, width, small, large);
            Ok::<(), EidosError>(())
        })?;

    let small_horizontal = small_horizontal.as_slice();
    let large_horizontal = large_horizontal.as_slice();
    let execution = row_execution::for_each_visible_row_mut(dst, 0, |y, output| {
        let sy0 = y.saturating_sub(1);
        let sy2 = (y + 1).min(height - 1);
        let ly0 = y.saturating_sub(2);
        let ly1 = y.saturating_sub(1);
        let ly3 = (y + 1).min(height - 1);
        let ly4 = (y + 2).min(height - 1);
        let small_row = |yy: usize| &small_horizontal[yy * width..(yy + 1) * width];
        let large_row = |yy: usize| &large_horizontal[yy * width..(yy + 1) * width];
        dog_combine_1_2_full_row(
            small_row(sy0),
            small_row(y),
            small_row(sy2),
            large_row(ly0),
            large_row(ly1),
            large_row(y),
            large_row(ly3),
            large_row(ly4),
            output,
        );
        Ok(())
    })?;
    debug_assert!(execution.used_rayon());
    Ok(execution)
}

fn dog_combine_1_2_clamp_row(
    y: usize,
    height: usize,
    width: usize,
    small_ring: &[DogSum],
    large_ring: &[DogSum],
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

    dog_combine_1_2_full_row(s0, s1, s2, l0, l1, l2, l3, l4, &mut dst[..width]);
}

#[allow(clippy::too_many_arguments)]
fn dog_combine_1_2_full_row(
    s0: &[DogSum],
    s1: &[DogSum],
    s2: &[DogSum],
    l0: &[DogSum],
    l1: &[DogSum],
    l2: &[DogSum],
    l3: &[DogSum],
    l4: &[DogSum],
    dst: &mut [u8],
) {
    #[cfg(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))]
    let x = super::neon::dog_combine_1_2_clamp_row(s0, s1, s2, l0, l1, l2, l3, l4, dst);
    #[cfg(all(
        not(all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        )),
        feature = "x86",
        any(target_arch = "x86", target_arch = "x86_64")
    ))]
    let x = super::x86::dog_combine_1_2_clamp_row(s0, s1, s2, l0, l1, l2, l3, l4, dst);
    #[cfg(all(
        feature = "simd",
        not(any(
            all(
                feature = "neon",
                any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
            ),
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
        ))
    ))]
    let x = vector::combine_row([s0, s1, s2], [l0, l1, l2, l3, l4], dst);
    // Both passes on the portable-array backend measured over 2x slower than
    // these scalar loops, which LLVM auto-vectorizes in `u16` lanes.
    #[cfg(not(any(
        feature = "simd",
        all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        ),
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
    )))]
    let x = 0;
    for x in x..dst.len() {
        dst[x] = dog_combine_pixel([s0[x], s1[x], s2[x]], [l0[x], l1[x], l2[x], l3[x], l4[x]]);
    }
}

/// `|small - large|` of one pixel's vertical passes. The sums are
/// non-negative, and the large one needs the full `u16` range.
#[inline(always)]
#[allow(clippy::unnecessary_cast)] // `DogSum` is `u16` in most builds.
fn dog_combine_pixel(s: [DogSum; 3], l: [DogSum; 5]) -> u8 {
    let [s0, s1, s2] = s.map(|sum| sum as u16);
    let [l0, l1, l2, l3, l4] = l.map(|sum| sum as u16);
    let small = (s0 + 2 * s1 + s2 + 8) >> 4;
    let large = (l0 + 4 * l1 + 6 * l2 + 4 * l3 + l4 + 128) >> 8;
    small.abs_diff(large) as u8
}

fn ensure_horizontal_rows_1_2(
    rows: &LumaRows<'_>,
    width: usize,
    y: usize,
    small_ring: &mut [DogSum],
    small_tags: &mut [usize],
    large_ring: &mut [DogSum],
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
        LumaSourceKind::Yuyv | LumaSourceKind::Uyvy => {
            let luma_row = ensure_yuyv_luma_row(row, width, y, packed_luma_ring, packed_luma_tags)?;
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
    rows: &LumaRows<'_>,
    width: usize,
    y: usize,
    radius: usize,
    ring: &mut [DogSum],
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
        LumaSourceKind::Yuyv | LumaSourceKind::Uyvy => {
            let luma_row = ensure_yuyv_luma_row(row, width, y, packed_luma_ring, packed_luma_tags)?;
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

/// The decoded luma of a YUYV or UYVY row, cached in the ring.
fn ensure_yuyv_luma_row<'a>(
    row: eidos_frame::LumaRow<'_>,
    width: usize,
    y: usize,
    luma_ring: &'a mut [u8],
    luma_tags: &mut [usize],
) -> EidosResult<&'a [u8]> {
    let slot = y % luma_tags.len();
    let out = &mut luma_ring[slot * width..(slot + 1) * width];
    if luma_tags[slot] != y {
        row.copy_luma_to(out)?;
        luma_tags[slot] = y;
    }
    Ok(out)
}

fn horizontal_row_u8(row: &[u8], width: usize, radius: usize, out: &mut [DogSum]) {
    match radius {
        1 => horizontal_row_u8_radius1(row, width, out),
        2 => horizontal_row_u8_radius2(row, width, out),
        _ => {}
    }
}

fn horizontal_rows_u8_radius1_radius2(
    row: &[u8],
    width: usize,
    radius1: &mut [DogSum],
    radius2: &mut [DogSum],
) {
    #[cfg(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))]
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
        not(all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        )),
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
        let value = DogSum::from(row[0]);
        radius1[0] = 4 * value;
        radius2[0] = 16 * value;
        return;
    }
    if width == 2 {
        let left = DogSum::from(row[0]);
        let right = DogSum::from(row[1]);
        radius1[0] = 3 * left + right;
        radius1[1] = left + 3 * right;
        radius2[0] = 11 * left + 5 * right;
        radius2[1] = 5 * left + 11 * right;
        return;
    }
    radius1[0] = 3 * DogSum::from(row[0]) + DogSum::from(row[1]);
    radius2[0] = 11 * DogSum::from(row[0]) + 4 * DogSum::from(row[1]) + DogSum::from(row[2]);
    radius1[1] = DogSum::from(row[0]) + 2 * DogSum::from(row[1]) + DogSum::from(row[2]);
    radius2[1] = 5 * DogSum::from(row[0])
        + 6 * DogSum::from(row[1])
        + 4 * DogSum::from(row[2])
        + DogSum::from(row[3.min(width - 1)]);
    horizontal_interior(row, width, Some(radius1), radius2);
    let penultimate = width - 2;
    radius1[penultimate] = DogSum::from(row[penultimate - 1])
        + 2 * DogSum::from(row[penultimate])
        + DogSum::from(row[penultimate + 1]);
    radius2[penultimate] = DogSum::from(row[width.saturating_sub(4)])
        + 4 * DogSum::from(row[width - 3])
        + 6 * DogSum::from(row[width - 2])
        + 5 * DogSum::from(row[width - 1]);
    radius1[width - 1] = DogSum::from(row[width - 2]) + 3 * DogSum::from(row[width - 1]);
    radius2[width - 1] = DogSum::from(row[width - 3])
        + 4 * DogSum::from(row[width - 2])
        + 11 * DogSum::from(row[width - 1]);
}

fn horizontal_row_u8_radius1(row: &[u8], width: usize, out: &mut [DogSum]) {
    if width == 0 {
        return;
    }
    if width == 1 {
        out[0] = 4 * DogSum::from(row[0]);
        return;
    }
    out[0] = 3 * DogSum::from(row[0]) + DogSum::from(row[1]);
    for x in 1..width - 1 {
        out[x] = DogSum::from(row[x - 1]) + 2 * DogSum::from(row[x]) + DogSum::from(row[x + 1]);
    }
    out[width - 1] = DogSum::from(row[width - 2]) + 3 * DogSum::from(row[width - 1]);
}

fn horizontal_row_u8_radius2(row: &[u8], width: usize, out: &mut [DogSum]) {
    #[cfg(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))]
    {
        let row_len = width.min(row.len());
        let out_len = width.min(out.len());
        if super::neon::horizontal_row_u8_radius2(&row[..row_len], &mut out[..out_len]) {
            return;
        }
    }
    #[cfg(all(
        not(all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        )),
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
        out[0] = 16 * DogSum::from(row[0]);
        return;
    }
    if width == 2 {
        out[0] = 11 * DogSum::from(row[0]) + 5 * DogSum::from(row[1]);
        out[1] = 5 * DogSum::from(row[0]) + 11 * DogSum::from(row[1]);
        return;
    }
    out[0] = 11 * DogSum::from(row[0]) + 4 * DogSum::from(row[1]) + DogSum::from(row[2]);
    out[1] = 5 * DogSum::from(row[0])
        + 6 * DogSum::from(row[1])
        + 4 * DogSum::from(row[2])
        + DogSum::from(row[3.min(width - 1)]);
    horizontal_interior(row, width, None, out);
    out[width - 2] = DogSum::from(row[width.saturating_sub(4)])
        + 4 * DogSum::from(row[width - 3])
        + 6 * DogSum::from(row[width - 2])
        + 5 * DogSum::from(row[width - 1]);
    out[width - 1] = DogSum::from(row[width - 3])
        + 4 * DogSum::from(row[width - 2])
        + 11 * DogSum::from(row[width - 1]);
}

/// Columns `2..width - 2` of the radius-1 (when given) and radius-2
/// horizontal sums, whose taps need no clamping.
#[cfg(not(all(
    feature = "simd",
    not(any(
        all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        ),
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
    ))
)))]
fn horizontal_interior(
    row: &[u8],
    width: usize,
    radius1: Option<&mut [DogSum]>,
    radius2: &mut [DogSum],
) {
    let interior = 2..width.saturating_sub(2);
    let radius2_at = |x: usize| {
        DogSum::from(row[x - 2])
            + 4 * DogSum::from(row[x - 1])
            + 6 * DogSum::from(row[x])
            + 4 * DogSum::from(row[x + 1])
            + DogSum::from(row[x + 2])
    };
    // One branch-free loop per case, as LLVM vectorizes them.
    match radius1 {
        Some(radius1) => {
            for x in interior {
                radius1[x] =
                    DogSum::from(row[x - 1]) + 2 * DogSum::from(row[x]) + DogSum::from(row[x + 1]);
                radius2[x] = radius2_at(x);
            }
        }
        None => {
            for x in interior {
                radius2[x] = radius2_at(x);
            }
        }
    }
}

fn materialize_luma(
    rows: &LumaRows<'_>,
    width: usize,
    height: usize,
    dst: &mut [u8],
) -> EidosResult<()> {
    if width == 0 || height == 0 {
        return Ok(());
    }
    #[cfg(feature = "rayon")]
    if row_execution::auto_prefers_rayon(height, width.saturating_mul(height)) {
        return dst
            .par_chunks_mut(width)
            .take(height)
            .enumerate()
            .try_for_each(|(y, out)| rows.row(y)?.copy_luma_to(out).map(|_| ()));
    }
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
            LumaSourceKind::Uyvy => {
                row.copy_luma_to(out)?;
            }
            LumaSourceKind::PackedColor(channels) => {
                eidos_frame::packed_luma_row(channels, width, row.data(), out);
            }
        }
    }
    Ok(())
}

/// Work hint of the parallel radius-1/radius-2 DoG route on `source` rows;
/// derived luma adds a decode pass, which on the CM5 at 1080p ran at
/// 0.34-0.39x of the serial rings.
pub(crate) const fn dog_work_hint(
    source: LumaSourceKind,
) -> eidos_frame::row_execution::RowExecutionWorkHint {
    match source {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            eidos_frame::row_execution::RowExecutionWorkHint::Balanced
        }
        LumaSourceKind::Yuyv | LumaSourceKind::Uyvy | LumaSourceKind::PackedColor(_) => {
            eidos_frame::row_execution::RowExecutionWorkHint::LightNative
        }
    }
}
