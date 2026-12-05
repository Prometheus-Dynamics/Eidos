//! The preview of `calibration.camera`: the detected boards drawn on a copy of
//! the very frame they were detected in, so the overlay cannot lag the image.

use daedalus_cpu_author::Fault;
use eidos_draw::{BlendMode, ClipMode, DrawConfig, PointI, PrimitiveDrawer, Rgba8, Stroke};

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
    frame: &StyxFrame,
    boards: &[FoundBoard],
) -> Result<StyxFrame, Fault> {
    if boards.is_empty() {
        return Ok(frame.clone());
    }
    let read = read_frame(frame).map_err(node_error)?;
    let mut dst = pool.acquire(read.frame_ref()).map_err(node_error)?;
    let mut outline = drawer(3);
    let mut crosses = drawer(1);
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
    let mut points = Vec::new();
    for board in boards {
        points.clear();
        points.extend(board.outline.iter().copied().map(pixel));
        let colour = if board.acceptable { white } else { black };
        if points.len() >= 2 {
            outline
                .polyline(&mut dst, &points, true, colour)
                .map_err(node_error)?;
        }
        for &corner in &board.corners {
            let c = pixel(corner);
            crosses
                .line(
                    &mut dst,
                    PointI {
                        x: c.x - CROSS,
                        y: c.y,
                    },
                    PointI {
                        x: c.x + CROSS,
                        y: c.y,
                    },
                    white,
                )
                .map_err(node_error)?;
            crosses
                .line(
                    &mut dst,
                    PointI {
                        x: c.x,
                        y: c.y - CROSS,
                    },
                    PointI {
                        x: c.x,
                        y: c.y + CROSS,
                    },
                    white,
                )
                .map_err(node_error)?;
        }
    }
    pool.finish(dst)
}
