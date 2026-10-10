//! Calibration board layouts and the object point of every corner id.
//!
//! Both boards use one frame: the origin is the first inner corner (the
//! chessboard's top-left inner corner), `x` runs along the columns, `y` down
//! the rows, metres, `z = 0`. Corner ids run row-major over the inner
//! corners.
//!
//! The ChArUco layout puts square `(row, col)` (row 0 at the top, col 0 at
//! the left) at `x` in `[(col - 1) s, col s]`, `y` in `[(row - 1) s, row s]`.
//! Squares with `(row + col)` even are black, the others white; the markers
//! sit in the white squares, centred, numbered row-major from 0 (marker `k`
//! is dictionary id `k`).

use eidos_aruco::ArucoDictionaryKind;
use eidos_calibration::{CheckerboardPattern, Point2, Point3};

/// A plain chessboard: `inner_rows x inner_cols` inner corners.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChessboardBoard {
    pub inner_rows: u32,
    pub inner_cols: u32,
    pub square_size_m: f64,
}

impl ChessboardBoard {
    /// `None` unless both inner counts are at least 2 and the square size is
    /// positive and finite.
    pub fn new(inner_rows: u32, inner_cols: u32, square_size_m: f64) -> Option<Self> {
        (inner_rows >= 2 && inner_cols >= 2 && square_size_m.is_finite() && square_size_m > 0.0)
            .then_some(Self {
                inner_rows,
                inner_cols,
                square_size_m,
            })
    }

    pub fn corner_count(self) -> usize {
        self.inner_rows as usize * self.inner_cols as usize
    }

    /// The object point of corner `id` (row-major), `None` when out of range.
    pub fn object_point(self, id: u32) -> Option<Point3> {
        if id as usize >= self.corner_count() {
            return None;
        }
        let row = id / self.inner_cols;
        let col = id % self.inner_cols;
        Some(Point3 {
            x: f64::from(col) * self.square_size_m,
            y: f64::from(row) * self.square_size_m,
            z: 0.0,
        })
    }

    /// Object points of every corner, in id order.
    pub fn object_points(self) -> Vec<Point3> {
        (0..self.corner_count() as u32)
            .filter_map(|id| self.object_point(id))
            .collect()
    }

    /// The same board as the solver's [`CheckerboardPattern`].
    pub fn pattern(self) -> CheckerboardPattern {
        CheckerboardPattern::new(self.inner_cols, self.inner_rows, self.square_size_m)
    }
}

/// A ChArUco board: a `squares_x x squares_y` chessboard whose white squares
/// carry ArUco markers from `dictionary`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CharucoBoard {
    pub squares_x: u32,
    pub squares_y: u32,
    pub square_size_m: f64,
    pub marker_size_m: f64,
    pub dictionary: ArucoDictionaryKind,
}

impl CharucoBoard {
    /// `None` unless there are at least 2 squares on each side, the square
    /// and marker sizes are positive and finite with the marker smaller than
    /// its square, and the dictionary has a marker for every white square.
    pub fn new(
        squares_x: u32,
        squares_y: u32,
        square_size_m: f64,
        marker_size_m: f64,
        dictionary: ArucoDictionaryKind,
    ) -> Option<Self> {
        let board = Self {
            squares_x,
            squares_y,
            square_size_m,
            marker_size_m,
            dictionary,
        };
        let sizes_ok = square_size_m.is_finite()
            && square_size_m > 0.0
            && marker_size_m.is_finite()
            && marker_size_m > 0.0
            && marker_size_m < square_size_m;
        let enough_markers =
            board.marker_count() <= eidos_aruco::dictionary(dictionary).marker_count;
        (squares_x >= 2 && squares_y >= 2 && sizes_ok && enough_markers).then_some(board)
    }

    /// Inner corners per row and column: `(squares - 1)`.
    pub fn corner_count(self) -> usize {
        (self.squares_x as usize - 1) * (self.squares_y as usize - 1)
    }

    /// White squares, one marker each.
    pub fn marker_count(self) -> usize {
        (self.squares_x as usize * self.squares_y as usize) / 2
    }

    /// The `(row, col)` of the white square that carries marker `marker_id`.
    pub fn marker_square(self, marker_id: u32) -> Option<(u32, u32)> {
        let mut index = 0u32;
        for row in 0..self.squares_y {
            for col in 0..self.squares_x {
                if (row + col) % 2 == 1 {
                    if index == marker_id {
                        return Some((row, col));
                    }
                    index += 1;
                }
            }
        }
        None
    }

    /// The four corners of marker `marker_id` in board coordinates, in marker
    /// order: top-left, top-right, bottom-right, bottom-left (clockwise on
    /// screen, as the ArUco detector reports them).
    pub fn marker_corners(self, marker_id: u32) -> Option<[Point2; 4]> {
        let (row, col) = self.marker_square(marker_id)?;
        let s = self.square_size_m;
        let half = self.marker_size_m * 0.5;
        let cx = (f64::from(col) - 0.5) * s;
        let cy = (f64::from(row) - 0.5) * s;
        Some([
            Point2 {
                x: cx - half,
                y: cy - half,
            },
            Point2 {
                x: cx + half,
                y: cy - half,
            },
            Point2 {
                x: cx + half,
                y: cy + half,
            },
            Point2 {
                x: cx - half,
                y: cy + half,
            },
        ])
    }

    /// The object point of chessboard corner `id` (row-major), `None` when
    /// out of range.
    pub fn object_point(self, id: u32) -> Option<Point2> {
        if id as usize >= self.corner_count() {
            return None;
        }
        let per_row = self.squares_x - 1;
        let row = id / per_row;
        let col = id % per_row;
        Some(Point2 {
            x: f64::from(col) * self.square_size_m,
            y: f64::from(row) * self.square_size_m,
        })
    }

    /// Object points of every chessboard corner, in id order.
    pub fn object_points(self) -> Vec<Point2> {
        (0..self.corner_count() as u32)
            .filter_map(|id| self.object_point(id))
            .collect()
    }
}
