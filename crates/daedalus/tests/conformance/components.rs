//! The `mask.components` cases, and the `mask.filters` area cleanups built
//! on them: `eidos_mask::ConnectedComponents`, `RemoveSmallNoise` and
//! `RemoveSmallHoles` (the reference and this build's CPU path, on a strided
//! mask frame) against `eidos_daedalus::gpu::GpuComponents`: every label,
//! every component (label, area, box) in order, every mask byte.
//!
//! The jobs walk the CPU's routes: 4- and 8-connected components; the label
//! image of every algorithm (run length, block 2x2 run length, decision
//! tree, flood fill); the run-length and block 2x2 statistics without a
//! label image (the online 16-bit route, and its fallback to 32-bit labels
//! on the 512 x 512 dot grid, whose 65536 components pass 65534); the workspace
//! released between calls; the component filter at every bound; the
//! cleanups at areas 0, 1, 4, 64 and u32::MAX. The CPU must refuse the
//! 65536 x 1 mask on every run-length route (16-bit runs) and the GPU with
//! it; the decision tree and the hole fill take it.

use eidos_mask::{
    AreaCleanupConfig, Component, ComponentFilterConfig, ConnectedComponents,
    ConnectedComponentsAlgorithm, ConnectedComponentsArgs, Connectivity, MaskInPlaceArgs,
    RemoveSmallHoles, RemoveSmallNoise,
};

use super::contour::{contour_inputs, drawn, spiral};
use super::mask::{mask_bytes, mask_frame};
use super::motion::xorshift;
use super::{Input, Output};

#[cfg(feature = "gpu")]
type Device = eidos_daedalus::gpu::GpuDevice;

#[cfg(feature = "gpu")]
fn kernel(device: &Device) -> eidos_daedalus::gpu::GpuComponents {
    eidos_daedalus::gpu::GpuComponents::new(device).expect("kernel")
}

use ConnectedComponentsAlgorithm::{Block2x2RunLength, BlockDecisionTree, FloodFill, RunLength};

const CONNECTIVITIES: [Connectivity; 2] = [Connectivity::Four, Connectivity::Eight];

/// The contour masks, a spiral long enough to take more than one batch of
/// propagation steps, a dot grid of 65536 components (past the 65534 the
/// CPU's online 16-bit labels number), and a 65536 x 1 noise row past the
/// 16-bit runs.
pub(super) fn component_inputs() -> Vec<Input> {
    let mut out = contour_inputs();
    out.push(spiral(160, 120));
    out.push(drawn("dots 512x512", 512, 512, |x, y| {
        x % 2 == 0 && y % 2 == 0
    }));
    let mut seed = 0x3c6e_f372_fe94_f82bu64;
    let w = 65536;
    let mask = (0..w)
        .map(|_| {
            let r = xorshift(&mut seed);
            if r.is_multiple_of(3) { 0 } else { 255 }
        })
        .collect();
    out.push(Input::grey(format!("noise {w}x1"), w, 1, mask));
    out
}

/// The inputs of the filter case: the component inputs but the 65536-dot
/// grid, on which the CPU drops the filter (its online route falls back to
/// the 32-bit labels without it past 65534 components).
pub(super) fn filter_inputs() -> Vec<Input> {
    component_inputs()
        .into_iter()
        .filter(|input| input.name != "dots 512x512")
        .collect()
}

/// A refused job's bytes.
const REFUSED: u8 = 0xee;

fn encode_components(out: &mut Vec<u8>, items: &[Component]) {
    out.extend((items.len() as u32).to_le_bytes());
    for c in items {
        for v in [c.label, c.area, c.min_x, c.min_y, c.max_x, c.max_y] {
            out.extend(v.to_le_bytes());
        }
    }
}

fn encode_labels(out: &mut Vec<u8>, labels: &[u32]) {
    out.extend((labels.len() as u32).to_le_bytes());
    for v in labels {
        out.extend(v.to_le_bytes());
    }
}

fn encode<E>(out: &mut Vec<u8>, result: Result<Vec<Component>, E>) {
    match result {
        Ok(items) => encode_components(out, &items),
        Err(_) => out.push(REFUSED),
    }
}

// ---------------------------------------------------------------- labels

const LABEL_ALGORITHMS: [ConnectedComponentsAlgorithm; 4] =
    [RunLength, Block2x2RunLength, BlockDecisionTree, FloodFill];

fn cpu_labels(
    op: &mut ConnectedComponents,
    input: &Input,
    out: &mut Vec<u8>,
    apply: impl FnOnce(&mut ConnectedComponents, ConnectedComponentsArgs<'_>) -> bool,
) {
    let frame = mask_frame(&input.grey, input.width, input.height);
    if apply(op, ConnectedComponentsArgs { mask: &frame }) {
        encode_labels(out, op.labels());
        encode_components(out, &op.components().items);
    } else {
        out.push(REFUSED);
    }
}

#[cfg(feature = "gpu")]
fn gpu_labels(
    gpu: &mut eidos_daedalus::gpu::GpuComponents,
    device: &Device,
    algorithm: ConnectedComponentsAlgorithm,
    connectivity: Connectivity,
    input: &Input,
    out: &mut Vec<u8>,
) {
    match gpu.label(
        device,
        algorithm,
        connectivity,
        input.width,
        input.height,
        &input.grey,
    ) {
        Ok((labels, items)) => {
            encode_labels(out, &labels);
            encode_components(out, &items);
        }
        Err(_) => out.push(REFUSED),
    }
}

pub(super) fn labels_cpu(input: &Input) -> Output {
    let mut out = Vec::new();
    for connectivity in CONNECTIVITIES {
        for algorithm in LABEL_ALGORITHMS {
            let mut op =
                ConnectedComponents::with_algorithm_and_connectivity(algorithm, connectivity);
            cpu_labels(&mut op, input, &mut out, |op, args| op.apply(args).is_ok());
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn labels_gpu(device: &Device, input: &Input) -> Output {
    let mut gpu = kernel(device);
    let mut out = Vec::new();
    for connectivity in CONNECTIVITIES {
        for algorithm in LABEL_ALGORITHMS {
            gpu_labels(&mut gpu, device, algorithm, connectivity, input, &mut out);
        }
    }
    Output::Bytes(out)
}

// ---------------------------------------------------------------- stats

pub(super) fn stats_cpu(input: &Input) -> Output {
    let frame = mask_frame(&input.grey, input.width, input.height);
    let mut out = Vec::new();
    for connectivity in CONNECTIVITIES {
        let mut op = ConnectedComponents::with_connectivity(connectivity);
        encode(
            &mut out,
            op.apply_without_label_image(ConnectedComponentsArgs { mask: &frame })
                .map(|c| c.items.clone()),
        );
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn stats_gpu(device: &Device, input: &Input) -> Output {
    let mut gpu = kernel(device);
    let mut out = Vec::new();
    for connectivity in CONNECTIVITIES {
        encode(
            &mut out,
            gpu.stats(device, connectivity, input.width, input.height, &input.grey),
        );
    }
    Output::Bytes(out)
}

/// The masks a reused op labels in turn, the workspace released after
/// each: the input, an empty mask and the input's complement.
fn reuse_masks(input: &Input) -> [Vec<u8>; 3] {
    [
        input.grey.clone(),
        vec![0; input.grey.len()],
        input
            .grey
            .iter()
            .map(|&v| if v == 0 { 9 } else { 0 })
            .collect(),
    ]
}

pub(super) fn release_cpu(input: &Input) -> Output {
    let mut out = Vec::new();
    for connectivity in CONNECTIVITIES {
        let mut op = ConnectedComponents::with_connectivity(connectivity);
        for mask in reuse_masks(input) {
            let frame = mask_frame(&mask, input.width, input.height);
            let ok = op
                .apply_without_label_image(ConnectedComponentsArgs { mask: &frame })
                .is_ok();
            let items = op.take_components_and_release_retained_workspace().items;
            encode(&mut out, if ok { Ok(items) } else { Err(()) });
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn release_gpu(device: &Device, input: &Input) -> Output {
    let mut gpu = kernel(device);
    let mut out = Vec::new();
    for connectivity in CONNECTIVITIES {
        for mask in reuse_masks(input) {
            encode(
                &mut out,
                gpu.stats(device, connectivity, input.width, input.height, &mask),
            );
            gpu.release_retained_workspace(device).expect("release");
        }
    }
    Output::Bytes(out)
}

pub(super) fn block2x2_cpu(input: &Input) -> Output {
    let frame = mask_frame(&input.grey, input.width, input.height);
    let mut out = Vec::new();
    for connectivity in CONNECTIVITIES {
        let mut op =
            ConnectedComponents::with_algorithm_and_connectivity(Block2x2RunLength, connectivity);
        encode(
            &mut out,
            op.apply_block2x2_run_length_without_label_image(ConnectedComponentsArgs {
                mask: &frame,
            })
            .map(|c| c.items.clone()),
        );
        cpu_labels(&mut op, input, &mut out, |op, args| {
            op.apply_block2x2_run_length(args).is_ok()
        });
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn block2x2_gpu(device: &Device, input: &Input) -> Output {
    let mut gpu = kernel(device);
    let mut out = Vec::new();
    for connectivity in CONNECTIVITIES {
        encode(
            &mut out,
            gpu.stats(device, connectivity, input.width, input.height, &input.grey),
        );
        gpu_labels(
            &mut gpu,
            device,
            Block2x2RunLength,
            connectivity,
            input,
            &mut out,
        );
    }
    Output::Bytes(out)
}

// ---------------------------------------------------------------- filter

/// The filters: none, the quad-like candidate gate (area 64, sides 8,
/// aspect 3), every other bound (each width and height bound alone in one
/// filter), bounds at the saturating limits, and two
/// that single pixels meet exactly at every bound (each comparison's
/// equality decides).
fn filters() -> [ComponentFilterConfig; 8] {
    let none = ComponentFilterConfig::default();
    [
        none,
        ComponentFilterConfig {
            min_area: Some(64),
            min_width: Some(8),
            min_height: Some(8),
            max_aspect_x100: Some(300),
            ..none
        },
        ComponentFilterConfig {
            min_area: Some(2),
            max_area: Some(400),
            min_width: Some(2),
            max_width: Some(30),
            max_height: Some(25),
            min_extent_percent: Some(40),
            max_extent_percent: Some(90),
            ..none
        },
        ComponentFilterConfig {
            min_width: Some(3),
            max_height: Some(4),
            ..none
        },
        ComponentFilterConfig {
            min_height: Some(2),
            min_aspect_x100: Some(150),
            max_aspect_x100: Some(600),
            ..none
        },
        ComponentFilterConfig {
            max_area: Some(u32::MAX),
            max_width: Some(u32::MAX),
            min_extent_percent: Some(0),
            max_extent_percent: Some(u32::MAX),
            min_aspect_x100: Some(100),
            max_aspect_x100: Some(u32::MAX),
            ..none
        },
        ComponentFilterConfig {
            min_area: Some(1),
            min_width: Some(1),
            min_height: Some(1),
            min_extent_percent: Some(100),
            max_extent_percent: Some(100),
            min_aspect_x100: Some(100),
            max_aspect_x100: Some(100),
            ..none
        },
        ComponentFilterConfig {
            max_area: Some(1),
            max_width: Some(1),
            max_height: Some(1),
            ..none
        },
    ]
}

pub(super) fn filter_cpu(input: &Input) -> Output {
    let frame = mask_frame(&input.grey, input.width, input.height);
    let mut out = Vec::new();
    for connectivity in CONNECTIVITIES {
        for filter in filters() {
            let mut op = ConnectedComponents::with_connectivity(connectivity);
            encode(
                &mut out,
                op.apply_without_label_image_with_component_filter(
                    ConnectedComponentsArgs { mask: &frame },
                    filter,
                )
                .map(|c| c.items.clone()),
            );
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn filter_gpu(device: &Device, input: &Input) -> Output {
    let mut gpu = kernel(device);
    let mut out = Vec::new();
    for connectivity in CONNECTIVITIES {
        for filter in filters() {
            encode(
                &mut out,
                gpu.stats_filtered(
                    device,
                    connectivity,
                    filter,
                    input.width,
                    input.height,
                    &input.grey,
                ),
            );
        }
    }
    Output::Bytes(out)
}

// ---------------------------------------------------------------- cleanups

const AREAS: [u32; 5] = [0, 1, 4, 64, u32::MAX];

fn cleanup_cpu(input: &Input, apply: impl Fn(u32, MaskInPlaceArgs<'_>) -> bool) -> Output {
    let (w, h) = (input.width, input.height);
    let mut out = Vec::new();
    for max_area in AREAS {
        let mut frame = mask_frame(&input.grey, w, h);
        if apply(max_area, MaskInPlaceArgs { mask: &mut frame }) {
            out.extend(mask_bytes(&frame, w, h));
        } else {
            out.push(REFUSED);
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
fn cleanup_gpu(
    input: &Input,
    mut apply: impl FnMut(u32, &[u8]) -> Result<Vec<u8>, String>,
) -> Output {
    let mut out = Vec::new();
    for max_area in AREAS {
        match apply(max_area, &input.grey) {
            Ok(mask) => out.extend(mask),
            Err(_) => out.push(REFUSED),
        }
    }
    Output::Bytes(out)
}

pub(super) fn noise_cpu(input: &Input) -> Output {
    cleanup_cpu(input, |max_area, args| {
        RemoveSmallNoise::new(AreaCleanupConfig { max_area })
            .apply(args)
            .is_ok()
    })
}

#[cfg(feature = "gpu")]
pub(super) fn noise_gpu(device: &Device, input: &Input) -> Output {
    let mut gpu = kernel(device);
    cleanup_gpu(input, |max_area, mask| {
        gpu.remove_small_noise(device, max_area, input.width, input.height, mask)
    })
}

pub(super) fn holes_cpu(input: &Input) -> Output {
    cleanup_cpu(input, |max_area, args| {
        RemoveSmallHoles::new(AreaCleanupConfig { max_area })
            .apply(args)
            .is_ok()
    })
}

#[cfg(feature = "gpu")]
pub(super) fn holes_gpu(device: &Device, input: &Input) -> Output {
    let mut gpu = kernel(device);
    cleanup_gpu(input, |max_area, mask| {
        gpu.remove_small_holes(device, max_area, input.width, input.height, mask)
    })
}
