//! `detectors.tracked` on the GPU (`shaders/tracked_windows.wgsl`): the
//! tracked tag detector's window search,
//! [`eidos_detectors::aruco::TrackWindowSearch::apply_windows_mask_into`].
//!
//! The CPU thresholds each level window as a frame of only the window's
//! pixels, finds the window's candidate quads on its runs, rounds their
//! corners and keeps the quads whose corners all lie in the window's trusted
//! interior, moved to level pixels. Here each window's pixels are
//! thresholded by [`GpuMaskThreshold`] (the adaptive mean, the mask prep's
//! offset and polarity), [`GpuRunQuads::apply_mask`] finds the window's
//! candidates on that mask (the run route, the runs being the mask's
//! foreground), and one kernel rounds, filters and moves the candidates of
//! every window. The windows are the CPU's
//! ([`TrackWindowSearch::level_window_rois`], the work layout); the host
//! copies each window's pixels out of the level and sums the window areas
//! it returns; no other value is computed on the host.
//!
//! The settings come from the search (`window_route`, `None` where the
//! CPU's quad finder refuses the run route too). Refused where the CPU runs:
//! a threshold radius over 255, and levels of 2^28 pixels or more.
//! `tests/backend_conformance.rs` holds the op to the CPU, quad for quad, in
//! order, with the same pixel count; written, untested on board.

use eidos_aruco::{ArucoQuad, PointI};
use eidos_detectors::aruco::TrackWindowSearch;
use eidos_frame::FrameRoi;
use eidos_temporal::TrackRoi;

use super::GpuDevice;
use super::filter_common::groups;
use super::kernel::{ComputeKernel, Dispatch, bytes_u32};
use super::mask_threshold::{GpuMaskThreshold, WindowThreshold};
use super::run_quads::{GPU_RUN_QUADS_MAX_PIXELS, GpuRunQuads};

const SOURCE: &str = include_str!("shaders/tracked_windows.wgsl");

const CORNERS: usize = 0;
const OWNER: usize = 1;
const WINDOWS: usize = 2;
const OUT: usize = 3;
const SLOTS: usize = 4;
const PARAMS_LEN: u64 = 16;
const OUT_WORDS: usize = 9;

/// The tracked window search with its kernels and buffers, kept across
/// calls.
pub struct GpuTrackedWindows {
    threshold: GpuMaskThreshold,
    quads: GpuRunQuads,
    keep: ComputeKernel,
    rois: Vec<FrameRoi>,
}

fn u32_bytes(values: impl IntoIterator<Item = u32>) -> Vec<u8> {
    values.into_iter().flat_map(u32::to_le_bytes).collect()
}

impl GpuTrackedWindows {
    pub fn new(gpu: &GpuDevice) -> Result<Self, String> {
        Ok(Self {
            threshold: GpuMaskThreshold::new(gpu)?,
            quads: GpuRunQuads::new(gpu)?,
            keep: ComputeKernel::new(
                gpu,
                "eidos.detectors.tracked_windows",
                SOURCE,
                &[("keep", &[CORNERS, OWNER, WINDOWS, OUT])],
                PARAMS_LEN,
                SLOTS,
            )?,
            rois: Vec::new(),
        })
    }

    /// `search.apply_windows_mask_into(level, windows, frame_size,
    /// full_mask, quads)` on the `width` x `height` level `luma` (tight):
    /// the quads it leaves in `quads`, in its order, and the level pixels it
    /// returns.
    #[allow(clippy::too_many_arguments)]
    pub fn apply(
        &mut self,
        gpu: &GpuDevice,
        search: &TrackWindowSearch,
        luma: &[u8],
        width: usize,
        height: usize,
        windows: &[TrackRoi],
        frame_size: (u32, u32),
        full_mask: bool,
    ) -> Result<(Vec<ArucoQuad>, u64), String> {
        let route = search
            .window_route(full_mask)
            .ok_or("tracked windows: the quad finder takes no run route")?;
        let n = width
            .checked_mul(height)
            .filter(|&n| n < GPU_RUN_QUADS_MAX_PIXELS)
            .ok_or("tracked windows: a level of 2^28 pixels or more")?;
        if luma.len() != n {
            return Err("tracked windows: a level of other than width x height bytes".into());
        }
        let level = (width as u32, height as u32);
        search.level_window_rois(level, windows, frame_size, &mut self.rois);
        let rule = WindowThreshold::AdaptiveMean {
            offset: route.mask.adaptive.offset,
            inverted: route.mask.invert,
        };
        let mut pixels = 0u64;
        let mut corners: Vec<u32> = Vec::new();
        let mut owner: Vec<u32> = Vec::new();
        let mut crop = Vec::new();
        for (index, roi) in self.rois.iter().enumerate() {
            pixels += u64::from(roi.width) * u64::from(roi.height);
            let (x, w) = (roi.x as usize, roi.width as usize);
            crop.clear();
            for y in roi.y as usize..(roi.y + roi.height) as usize {
                crop.extend_from_slice(&luma[y * width + x..][..w]);
            }
            let mask = self.threshold.window(
                gpu,
                rule,
                route.mask.adaptive.radius,
                w,
                roi.height as usize,
                &crop,
            )?;
            let found = self
                .quads
                .apply_mask(gpu, route.quads, w, roi.height as usize, &mask)?;
            for candidate in &found {
                corners.extend(
                    candidate
                        .quad
                        .corners
                        .iter()
                        .flat_map(|p| [p.x.to_bits(), p.y.to_bits()]),
                );
                owner.push(index as u32);
            }
        }
        let count = owner.len();
        if count == 0 {
            return Ok((Vec::new(), pixels));
        }
        let boxes = u32_bytes(self.rois.iter().flat_map(|r| [r.x, r.y, r.width, r.height]));
        let k = &mut self.keep;
        k.write(gpu, CORNERS, &u32_bytes(corners))?;
        k.write(gpu, OWNER, &u32_bytes(owner))?;
        k.write(gpu, WINDOWS, &boxes)?;
        k.reserve(gpu, OUT, (count * OUT_WORDS * 4) as u64)?;
        let read = k.run(
            gpu,
            &u32_bytes([level.0, level.1, route.band, count as u32]),
            &[Dispatch {
                entry: 0,
                groups: groups(count, 64),
            }],
            &[(OUT, count * OUT_WORDS * 4)],
        )?;
        let words: Vec<u32> = bytes_u32(&read[0]).collect();
        let quads = words
            .as_chunks::<OUT_WORDS>()
            .0
            .iter()
            .filter(|w| w[0] == 1)
            .map(|w| ArucoQuad {
                corners: core::array::from_fn(|i| PointI {
                    x: w[1 + 2 * i] as i32,
                    y: w[2 + 2 * i] as i32,
                }),
            })
            .collect();
        Ok((quads, pixels))
    }
}
