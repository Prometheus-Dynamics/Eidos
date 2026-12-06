//! The preview of `calibration.camera`: the detected boards drawn on a copy of
//! the very frame they were detected in, so the overlay cannot lag the image.

use daedalus_cpu_author::Fault;
use eidos_draw::{
    BlendMode, ClipMode, DrawArgs, DrawConfig, DrawPrimitive, PointI, PrimitiveDrawer, Rgba8,
    Stroke,
};

use super::FoundBoard;
use crate::aruco::OverlayFramePool;
use crate::frames::{StyxFrame, read_frame};
use crate::support::node_error;

/// Half the arm of a corner's cross, pixels.
const CROSS: i32 = 4;

fn drawer(thickness: u32) -> PrimitiveDrawer {
    PrimitiveDrawer::new(DrawConfig {
        clip: ClipMode::Clip,
        blend: BlendMode::Replace,
        stroke: Stroke {
            thickness,
            ..Stroke::default()
        },
    })
}

/// Reusable drawers and primitive batches for [`draw_boards`], avoiding
/// per-frame allocations and per-corner `PrimitiveDrawer` dispatch overhead.
pub(crate) struct PreviewScratch {
    outline: PrimitiveDrawer,
    crosses: PrimitiveDrawer,
    outline_prims: Vec<DrawPrimitive>,
    cross_prims: Vec<DrawPrimitive>,
}

impl Default for PreviewScratch {
    fn default() -> Self {
        Self {
            outline: drawer(3),
            crosses: drawer(1),
            outline_prims: Vec::new(),
            cross_prims: Vec::new(),
        }
    }
}

fn pixel(point: [f64; 2]) -> PointI {
    PointI {
        x: point[0].round() as i32,
        y: point[1].round() as i32,
    }
}

/// `frame` with `boards` drawn on a pooled copy of it: each board's outline
/// (white when its view is kept or would be, black when refused) and a cross
/// on every corner. No board: the frame itself, unchanged.
pub(crate) fn draw_boards(
    pool: &mut OverlayFramePool,
    scratch: &mut PreviewScratch,
    frame: &StyxFrame,
    boards: &[FoundBoard],
) -> Result<StyxFrame, Fault> {
    if boards.is_empty() {
        return Ok(frame.clone());
    }
    let read = read_frame(frame).map_err(node_error)?;
    let mut dst = pool.acquire(read.frame_ref()).map_err(node_error)?;
    let white = Rgba8 {
        r: 255,
        g: 255,
        b: 255,
        a: 255,
    };
    let black = Rgba8 {
        r: 0,
        g: 0,
        b: 0,
        a: 255,
    };
    scratch.outline_prims.clear();
    scratch.cross_prims.clear();
    for board in boards {
        let colour = if board.acceptable { white } else { black };
        let n = board.outline.len();
        if n >= 2 {
            let mut prev = pixel(board.outline[0]);
            for &pt in &board.outline[1..] {
                let cur = pixel(pt);
                scratch.outline_prims.push(DrawPrimitive::Line {
                    start: prev,
                    end: cur,
                    color: colour,
                });
                prev = cur;
            }
            if n > 2 {
                scratch.outline_prims.push(DrawPrimitive::Line {
                    start: prev,
                    end: pixel(board.outline[0]),
                    color: colour,
                });
            }
        }
        for &corner in &board.corners {
            let c = pixel(corner);
            scratch.cross_prims.push(DrawPrimitive::Line {
                start: PointI {
                    x: c.x - CROSS,
                    y: c.y,
                },
                end: PointI {
                    x: c.x + CROSS,
                    y: c.y,
                },
                color: white,
            });
            scratch.cross_prims.push(DrawPrimitive::Line {
                start: PointI {
                    x: c.x,
                    y: c.y - CROSS,
                },
                end: PointI {
                    x: c.x,
                    y: c.y + CROSS,
                },
                color: white,
            });
        }
    }
    if !scratch.outline_prims.is_empty() {
        scratch
            .outline
            .apply(DrawArgs {
                frame: &mut dst,
                primitives: &scratch.outline_prims,
            })
            .map_err(node_error)?;
    }
    if !scratch.cross_prims.is_empty() {
        scratch
            .crosses
            .apply(DrawArgs {
                frame: &mut dst,
                primitives: &scratch.cross_prims,
            })
            .map_err(node_error)?;
    }
    pool.finish(dst)
}
