use crate::{
    Contour, ContourConnectivity, ContourFinder, ContourFinderArgs, ContourFinderConfig,
    ContourHierarchyEntry, Contours, EidosResult, PointI,
};
use eidos_core::{
    CvDimensions, CvInstrumentedOp, CvMetricsLevel, CvOperationId, CvOperationMetrics,
    CvPathDeclaration, CvPathKind, CvPathPolicy, EidosError, FourCc,
};
use eidos_frame::validate_mask_dst;
use std::mem::size_of;

impl ContourFinder {
    pub fn new(config: ContourFinderConfig) -> Self {
        Self {
            config,
            mask: Vec::new(),
            labels: Vec::new(),
            hole_labels: Vec::new(),
            queue: Vec::new(),
            boundary_marks: Vec::new(),
            label_to_contour: Vec::new(),
            point_buffers: Vec::new(),
            contours: Contours::default(),
            hierarchy: Vec::new(),
            metrics: eidos_core::CvMetricsState::new(CvOperationId::ContourFinder),
        }
    }

    pub fn config(&self) -> ContourFinderConfig {
        self.config
    }

    pub fn reusable_point_buffers(&self) -> usize {
        self.point_buffers.len()
    }

    pub fn hierarchy(&self) -> &[ContourHierarchyEntry] {
        &self.hierarchy
    }

    pub fn external_indices(&self) -> impl Iterator<Item = usize> + '_ {
        self.hierarchy
            .iter()
            .enumerate()
            .filter_map(|(index, entry)| {
                (!entry.is_hole && entry.parent.is_none()).then_some(index)
            })
    }

    pub fn hole_indices(&self) -> impl Iterator<Item = usize> + '_ {
        self.hierarchy
            .iter()
            .enumerate()
            .filter_map(|(index, entry)| entry.is_hole.then_some(index))
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        CONTOUR_FINDER_PATHS
    }

    pub fn with_metrics_level(mut self, level: CvMetricsLevel) -> Self {
        self.set_metrics_level(level);
        self
    }

    pub fn apply(&mut self, args: ContourFinderArgs<'_>) -> EidosResult<&Contours> {
        let descriptor = args.mask.as_frame().descriptor();
        let dimensions = CvDimensions {
            width: descriptor.width,
            height: descriptor.height,
        };
        let timer = self
            .metrics
            .begin(descriptor.fourcc, descriptor.fourcc, dimensions, None);
        let kernel = contour_finder_kernel(descriptor.fourcc)?;
        validate_mask_dst(args.mask)?;
        let rows = args.mask.as_frame().visible_rows(0)?;
        let width = rows.row_bytes();
        let height = rows.len();
        let pixels = width
            .checked_mul(height)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "contour label buffer size overflowed",
            })?;
        if pixels > u32::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "contour queue index exceeds u32 capacity",
            });
        }
        self.labels.clear();
        self.labels.resize(pixels, 0);
        self.mask.clear();
        self.mask.resize(pixels, 0);
        materialize_mask(rows, width, height, &mut self.mask)?;
        self.hole_labels.clear();
        self.hole_labels.resize(pixels, 0);
        self.boundary_marks.clear();
        self.boundary_marks.resize(pixels, false);
        self.label_to_contour.clear();
        self.label_to_contour.push(None);
        self.hierarchy.clear();
        for contour in self.contours.items.drain(..) {
            self.point_buffers.push(contour.points);
        }

        let mut next_label = 1u32;
        for y in 0..height {
            for x in 0..width {
                let index = y * width + x;
                if self.mask[index] == 0 || self.labels[index] != 0 {
                    continue;
                }
                let contour = self.trace_component_boundary(width, height, x, y, next_label)?;
                if !contour.points.is_empty() {
                    let contour_index = self.contours.items.len();
                    self.contours.items.push(contour);
                    self.hierarchy.push(ContourHierarchyEntry::default());
                    if self.label_to_contour.len() <= next_label as usize {
                        self.label_to_contour.resize(next_label as usize + 1, None);
                    }
                    self.label_to_contour[next_label as usize] = Some(contour_index);
                }
                next_label = next_label.saturating_add(1);
            }
        }

        if !self.config.external_only {
            self.trace_hole_contours(width, height)?;
        }

        let scratch_bytes = self.labels.capacity() * size_of::<u32>()
            + self.mask.capacity()
            + self.hole_labels.capacity() * size_of::<u8>()
            + self.boundary_marks.capacity().div_ceil(8)
            + self.queue.capacity() * size_of::<u32>()
            + self.label_to_contour.capacity() * size_of::<Option<usize>>();
        self.metrics.select_path(kernel.path_kind);
        self.metrics.record_pixels(pixels as u64, 0);
        self.metrics.record_scratch_high_water(scratch_bytes);
        self.metrics.finish(timer);
        Ok(&self.contours)
    }

    fn trace_component_boundary(
        &mut self,
        width: usize,
        height: usize,
        start_x: usize,
        start_y: usize,
        label: u32,
    ) -> EidosResult<Contour> {
        self.queue.clear();
        let start = start_y * width + start_x;
        self.labels[start] = label;
        self.queue.push(start as u32);

        let mut points = self.point_buffers.pop().unwrap_or_default();
        points.clear();
        let mut contour = Contour { points };
        let mut head = 0usize;
        while head < self.queue.len() {
            let index = self.queue[head] as usize;
            head += 1;
            let x = index % width;
            let y = index / width;

            if is_boundary(&self.mask, width, height, x, y) {
                contour.points.push(PointI {
                    x: (x as i32).saturating_add(self.config.roi_offset.x),
                    y: (y as i32).saturating_add(self.config.roi_offset.y),
                });
            }

            for (nx, ny) in component_neighbors(self.config.connectivity, width, height, x, y) {
                self.try_enqueue(width, nx, ny, label);
            }
        }

        Ok(contour)
    }

    fn trace_hole_contours(&mut self, width: usize, height: usize) -> EidosResult<()> {
        for y in 0..height {
            for x in 0..width {
                let index = y * width + x;
                if self.hole_labels[index] != 0 || self.mask[index] != 0 {
                    continue;
                }
                if let Some((parent, contour)) =
                    self.trace_background_component(width, height, x, y)?
                {
                    let contour_index = self.contours.items.len();
                    self.contours.items.push(contour);
                    let next_sibling = self.hierarchy[parent].first_child;
                    self.hierarchy.push(ContourHierarchyEntry {
                        parent: Some(parent),
                        first_child: None,
                        next_sibling,
                        is_hole: true,
                    });
                    self.hierarchy[parent].first_child = Some(contour_index);
                }
            }
        }
        Ok(())
    }

    fn trace_background_component(
        &mut self,
        width: usize,
        height: usize,
        start_x: usize,
        start_y: usize,
    ) -> EidosResult<Option<(usize, Contour)>> {
        self.queue.clear();
        let start = start_y * width + start_x;
        self.hole_labels[start] = 1;
        self.queue.push(start as u32);
        let mut touches_frame_border = false;
        let mut parent = None;
        let mut parent_label = 0u32;

        let mut head = 0usize;
        while head < self.queue.len() {
            let index = self.queue[head] as usize;
            head += 1;
            let x = index % width;
            let y = index / width;
            touches_frame_border |= x == 0 || y == 0 || x + 1 == width || y + 1 == height;

            self.visit_background_neighbor(width, x.wrapping_sub(1), y, x > 0);
            self.visit_background_neighbor(width, x + 1, y, x + 1 < width);
            self.visit_background_neighbor(width, x, y.wrapping_sub(1), y > 0);
            self.visit_background_neighbor(width, x, y + 1, y + 1 < height);

            for (nx, ny) in component_neighbors(self.config.connectivity, width, height, x, y) {
                let neighbor_index = ny * width + nx;
                let label = self.labels[neighbor_index];
                if label == 0 {
                    continue;
                }
                self.boundary_marks[neighbor_index] = true;
                if parent.is_none() || label < parent_label {
                    parent_label = label;
                    parent = self
                        .label_to_contour
                        .get(label as usize)
                        .and_then(|contour| *contour);
                }
            }
        }

        if touches_frame_border {
            self.clear_marked_boundary(width, height);
            return Ok(None);
        }
        let Some(parent) = parent else {
            self.clear_marked_boundary(width, height);
            return Ok(None);
        };

        let mut points = self.point_buffers.pop().unwrap_or_default();
        points.clear();
        for yy in 0..height {
            for xx in 0..width {
                let index = yy * width + xx;
                if self.boundary_marks[index] {
                    points.push(PointI {
                        x: (xx as i32).saturating_add(self.config.roi_offset.x),
                        y: (yy as i32).saturating_add(self.config.roi_offset.y),
                    });
                    self.boundary_marks[index] = false;
                }
            }
        }
        Ok(Some((parent, Contour { points })))
    }

    #[allow(clippy::too_many_arguments)]
    fn visit_background_neighbor(&mut self, width: usize, nx: usize, ny: usize, in_bounds: bool) {
        if !in_bounds {
            return;
        }
        let index = ny * width + nx;
        if self.hole_labels[index] != 0 || self.mask[index] != 0 {
            return;
        }
        self.hole_labels[index] = 1;
        self.queue.push(index as u32);
    }

    fn clear_marked_boundary(&mut self, width: usize, height: usize) {
        for yy in 0..height {
            for xx in 0..width {
                self.boundary_marks[yy * width + xx] = false;
            }
        }
    }

    fn try_enqueue(&mut self, width: usize, x: usize, y: usize, label: u32) {
        let index = y * width + x;
        if self.labels[index] != 0 {
            return;
        }
        if self.mask[index] == 0 {
            return;
        }
        self.labels[index] = label;
        self.queue.push(index as u32);
    }
}

fn component_neighbors(
    connectivity: ContourConnectivity,
    width: usize,
    height: usize,
    x: usize,
    y: usize,
) -> impl Iterator<Item = (usize, usize)> {
    let include_diagonal = connectivity == ContourConnectivity::Eight;
    [
        (x.checked_sub(1), Some(y)),
        ((x + 1 < width).then_some(x + 1), Some(y)),
        (Some(x), y.checked_sub(1)),
        (Some(x), (y + 1 < height).then_some(y + 1)),
        (
            include_diagonal
                .then_some(())
                .and_then(|_| x.checked_sub(1)),
            include_diagonal
                .then_some(())
                .and_then(|_| y.checked_sub(1)),
        ),
        (
            include_diagonal
                .then_some(())
                .and_then(|_| (x + 1 < width).then_some(x + 1)),
            include_diagonal
                .then_some(())
                .and_then(|_| y.checked_sub(1)),
        ),
        (
            include_diagonal
                .then_some(())
                .and_then(|_| x.checked_sub(1)),
            include_diagonal
                .then_some(())
                .and_then(|_| (y + 1 < height).then_some(y + 1)),
        ),
        (
            include_diagonal
                .then_some(())
                .and_then(|_| (x + 1 < width).then_some(x + 1)),
            include_diagonal
                .then_some(())
                .and_then(|_| (y + 1 < height).then_some(y + 1)),
        ),
    ]
    .into_iter()
    .filter_map(|(x, y)| Some((x?, y?)))
}

impl Default for ContourFinderConfig {
    fn default() -> Self {
        Self {
            external_only: false,
            roi_offset: PointI { x: 0, y: 0 },
            connectivity: ContourConnectivity::Four,
        }
    }
}

impl Default for ContourFinder {
    fn default() -> Self {
        Self::new(ContourFinderConfig::default())
    }
}

impl CvInstrumentedOp for ContourFinder {
    fn operation_id(&self) -> CvOperationId {
        CvOperationId::ContourFinder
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ContourFinderKernel {
    format: FourCc,
    path_kind: CvPathKind,
    input_reads_per_pixel: u8,
}

macro_rules! contour_finder_kernels {
    ($(($format:expr, $reads:expr)),+ $(,)?) => {
        const CONTOUR_FINDER_KERNELS: &[ContourFinderKernel] = &[
            $(
                ContourFinderKernel {
                    format: $format,
                    path_kind: CvPathKind::Native,
                    input_reads_per_pixel: $reads,
                },
            )+
        ];

        const CONTOUR_FINDER_PATHS: &[CvPathDeclaration] = &[
            $(
                contour_path($format, $reads),
            )+
        ];
    };
}

contour_finder_kernels! {
    (FourCc::R8, 1),
    (FourCc::GREY, 1),
}

fn contour_finder_kernel(format: FourCc) -> EidosResult<&'static ContourFinderKernel> {
    CONTOUR_FINDER_KERNELS
        .iter()
        .find(|kernel| kernel.format == format)
        .ok_or(EidosError::UnsupportedFormat { fourcc: format })
}

const fn contour_path(fourcc: FourCc, input_reads_per_pixel: u8) -> CvPathDeclaration {
    CvPathDeclaration::new(
        CvOperationId::ContourFinder,
        CvPathKind::Native,
        fourcc,
        fourcc,
        input_reads_per_pixel,
        0,
    )
    .with_scratch(true)
}
fn materialize_mask(
    rows: eidos_core::VisibleRows<'_>,
    width: usize,
    height: usize,
    dst: &mut [u8],
) -> EidosResult<()> {
    for y in 0..height {
        let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "contour row is outside frame data",
        })?;
        dst[y * width..(y + 1) * width].copy_from_slice(&row.data()[..width]);
    }
    Ok(())
}

fn is_boundary(mask: &[u8], width: usize, height: usize, x: usize, y: usize) -> bool {
    x == 0
        || y == 0
        || x + 1 == width
        || y + 1 == height
        || mask[y * width + x - 1] == 0
        || mask[y * width + x + 1] == 0
        || mask[(y - 1) * width + x] == 0
        || mask[(y + 1) * width + x] == 0
}
