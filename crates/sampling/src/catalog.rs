//! The sampling operations as catalog entries (`eidos_core::catalog`).
//!
//! Each samples a frame's luma into an R8 frame: a grid of cell centres, a
//! patch, or a dense remap.

use eidos_core::catalog::{
    CatalogOp, IoKind, OpDescriptor, OpInputs, OpOutputs, OpParams, OpPort, boxed,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{CvOperationId, EidosResult, FourCc, FrameLease};
use eidos_frame::catalog::{ensure_frame, stamp};
use eidos_frame::{LumaPolicy, luma_source_ref};

use crate::{
    BorderMode, DenseRemapMap, GridSampler, InterpolationKernel, LumaGridSampler,
    LumaPatchExtractor, LumaRemapper, PatchOrigin, SamplePoint, SampleSize,
};

const FRAME_OUT: &[OpPort] = &[OpPort::new("frame", IoKind::Frame)];

/// Interpolation of `sampling.grid` and `sampling.remap`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::ParamEnum)]
pub enum SampleInterpolation {
    Nearest,
    Bilinear,
}

/// Parameters of `sampling.grid` ([`GridSampler`]): the cell centres
/// `origin + (i * step_x, j * step_y)`.
#[derive(Clone, Copy, Debug, PartialEq, eidos_core::OpParams)]
pub struct GridParams {
    /// First centre's x, in pixels.
    #[param(default = 0.5, unit = "px")]
    pub origin_x: f32,
    /// First centre's y, in pixels.
    #[param(default = 0.5, unit = "px")]
    pub origin_y: f32,
    /// Horizontal step, in pixels.
    #[param(default = 1.0, unit = "px")]
    pub step_x: f32,
    /// Vertical step, in pixels.
    #[param(default = 1.0, unit = "px")]
    pub step_y: f32,
    /// Columns; the output width.
    #[param(default = 16, range(1, 16384))]
    pub cells_x: usize,
    /// Rows; the output height.
    #[param(default = 16, range(1, 16384))]
    pub cells_y: usize,
    /// Interpolation.
    #[param(default = SampleInterpolation::Bilinear)]
    pub interpolation: SampleInterpolation,
    /// Pixels outside the frame.
    #[param(default = BorderMode::Clamp)]
    pub border: BorderMode,
}

/// Parameters of `sampling.patch`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct PatchParams {
    /// Left edge in pixels.
    #[param(default = 0, range(-16384, 16384), unit = "px")]
    pub x: i32,
    /// Top edge in pixels.
    #[param(default = 0, range(-16384, 16384), unit = "px")]
    pub y: i32,
    /// Width in pixels.
    #[param(default = 32, range(1, 16384), unit = "px")]
    pub width: usize,
    /// Height in pixels.
    #[param(default = 32, range(1, 16384), unit = "px")]
    pub height: usize,
    /// Pixels outside the frame.
    #[param(default = BorderMode::Clamp)]
    pub border: BorderMode,
}

/// Parameters of `sampling.remap`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct RemapParams {
    /// Interpolation.
    #[param(default = SampleInterpolation::Bilinear)]
    pub interpolation: SampleInterpolation,
    /// Pixels outside the frame.
    #[param(default = BorderMode::Clamp)]
    pub border: BorderMode,
}

/// Writes `samples`, `width` per row, into the R8 frame `dst`.
fn write_rows(samples: &[u8], width: usize, dst: &mut FrameLease) -> EidosResult<()> {
    dst.visible_rows_mut(0)?.for_each_row_mut(|y, mut row| {
        let data = row.data();
        let start = y * width;
        if let Some(source) = samples.get(start..start + width) {
            let len = data.len().min(width);
            data[..len].copy_from_slice(&source[..len]);
        }
    });
    Ok(())
}

struct GridOp {
    op: LumaGridSampler,
    params: GridParams,
    samples: Vec<u8>,
}

impl CatalogOp for GridOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let src = inputs.frame(0)?;
        let params = self.params;
        self.samples.resize(params.cells_x * params.cells_y, 0);
        self.op.sample_centers(
            params.border,
            luma_source_ref(src, LumaPolicy::PreferNative)?,
            GridSampler {
                origin: SamplePoint {
                    x: params.origin_x,
                    y: params.origin_y,
                },
                step_x: params.step_x,
                step_y: params.step_y,
                cells_x: params.cells_x,
                cells_y: params.cells_y,
            },
            match params.interpolation {
                SampleInterpolation::Nearest => InterpolationKernel::Nearest,
                SampleInterpolation::Bilinear => InterpolationKernel::Bilinear,
            },
            &mut self.samples,
        )?;
        let dst = outputs.get::<FrameLease>(0)?;
        ensure_frame(
            dst,
            FourCc::R8,
            params.cells_x as u32,
            params.cells_y as u32,
        )?;
        stamp(dst, src);
        write_rows(&self.samples, params.cells_x, dst)
    }
}

struct PatchOp {
    op: LumaPatchExtractor,
    params: PatchParams,
    samples: Vec<u8>,
}

impl CatalogOp for PatchOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let src = inputs.frame(0)?;
        let params = self.params;
        self.samples.resize(params.width * params.height, 0);
        self.op.fill(
            params.border,
            luma_source_ref(src, LumaPolicy::PreferNative)?,
            PatchOrigin {
                x: params.x,
                y: params.y,
            },
            SampleSize {
                width: params.width,
                height: params.height,
            },
            &mut self.samples,
        )?;
        let dst = outputs.get::<FrameLease>(0)?;
        ensure_frame(dst, FourCc::R8, params.width as u32, params.height as u32)?;
        stamp(dst, src);
        write_rows(&self.samples, params.width, dst)
    }
}

struct RemapOp {
    op: LumaRemapper,
    params: RemapParams,
    samples: Vec<u8>,
}

impl CatalogOp for RemapOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let src = inputs.frame(0)?;
        let map = inputs.get::<DenseRemapMap>(1)?;
        self.samples.resize(map.width * map.height, 0);
        let luma = luma_source_ref(src, LumaPolicy::PreferNative)?;
        match self.params.interpolation {
            SampleInterpolation::Nearest => {
                self.op
                    .remap_nearest(self.params.border, luma, map, &mut self.samples)?
            }
            SampleInterpolation::Bilinear => {
                self.op
                    .remap_bilinear(self.params.border, luma, map, &mut self.samples)?
            }
        }
        let dst = outputs.get::<FrameLease>(0)?;
        ensure_frame(dst, FourCc::R8, map.width as u32, map.height as u32)?;
        stamp(dst, src);
        write_rows(&self.samples, map.width, dst)
    }
}

/// Every sampling operation.
pub fn operations() -> &'static [OpDescriptor] {
    OPERATIONS
}

const OPERATIONS: &[OpDescriptor] = &[
    OpDescriptor {
        id: CvOperationId::SamplingGridSampler,
        name: "sampling.grid",
        summary: "Luma sampled at a grid of cell centres, as an R8 frame of `cells_x` x `cells_y`.",
        inputs: &[OpPort::new("frame", IoKind::Frame)],
        outputs: FRAME_OUT,
        params: GridParams::PARAMS,
        paths: LumaGridSampler::supported_paths,
        instantiate: |params| {
            boxed(GridOp {
                op: LumaGridSampler::new(),
                params: GridParams::from_params(params),
                samples: Vec::new(),
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::SamplingPatchExtractor,
        name: "sampling.patch",
        summary: "A luma patch of the frame, with the border rule outside it, as an R8 frame.",
        inputs: &[OpPort::new("frame", IoKind::Frame)],
        outputs: FRAME_OUT,
        params: PatchParams::PARAMS,
        paths: LumaPatchExtractor::supported_paths,
        instantiate: |params| {
            boxed(PatchOp {
                op: LumaPatchExtractor::new(),
                params: PatchParams::from_params(params),
                samples: Vec::new(),
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::SamplingRemapper,
        name: "sampling.remap",
        summary: "Luma sampled at the source point the `grid` input gives for each output pixel, as an R8 frame.",
        inputs: &[
            OpPort::new("frame", IoKind::Frame),
            OpPort::new("grid", IoKind::RemapGrid),
        ],
        outputs: FRAME_OUT,
        params: RemapParams::PARAMS,
        paths: LumaRemapper::supported_paths,
        instantiate: |params| {
            boxed(RemapOp {
                op: LumaRemapper::new(),
                params: RemapParams::from_params(params),
                samples: Vec::new(),
            })
        },
    },
];
