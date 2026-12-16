//! Calibration board layouts and the object point of every corner id.
//!
//! Both boards use one frame: the origin is the first inner corner (the
//! chessboard's top-left inner corner), `x` runs along the columns, `y` down
//! the rows, `z = 0`. Corner ids run row-major over the inner corners, the
//! first row first.
//!
//! Lengths are plain numbers in the caller's unit. Metres are the convention,
//! but nothing here depends on it: intrinsics do not change with the unit, and
//! extrinsics come out in the same unit as the square size.
//!
//! The ChArUco layout puts square `(row, col)` (row 0 at the top, col 0 at the
//! left) at `x` in `[(col - 1) s, col s]`, `y` in `[(row - 1) s, row s]`. See
//! [`CharucoLayout`] for which squares are black and which carry markers.

use core::fmt;
use eidos_aruco::{ArucoDictionaryKind, dictionary};
use eidos_calibration::{CheckerboardPattern, Point2, Point3};
#[allow(unused_imports)]
use eidos_core::prelude::*;

/// Why a board description is refused.
#[derive(Clone, Debug, PartialEq)]
pub enum BoardError {
    /// A chessboard needs at least two inner corners on each side.
    TooFewInnerCorners { inner_rows: u32, inner_cols: u32 },
    /// A ChArUco board needs at least two squares on each side.
    TooFewSquares { squares_x: u32, squares_y: u32 },
    /// A square or marker size is not a positive finite number.
    NonPositiveSize { name: &'static str, value: f64 },
    /// A marker must fit inside its square.
    MarkerNotSmallerThanSquare { marker_size: f64, square_size: f64 },
    /// The dictionary has fewer markers than the board has marker squares.
    DictionaryTooSmall {
        dictionary: ArucoDictionaryKind,
        needed: usize,
        available: usize,
    },
    /// An explicit id list does not give one id per marker square.
    MarkerIdCount { expected: usize, given: usize },
    /// The same dictionary id is listed more than once.
    DuplicateMarkerId(u32),
    /// The id is not a marker of the dictionary.
    MarkerIdNotInDictionary {
        id: u32,
        dictionary: ArucoDictionaryKind,
    },
}

impl fmt::Display for BoardError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooFewInnerCorners {
                inner_rows,
                inner_cols,
            } => write!(
                f,
                "a chessboard needs at least 2 inner corners per side, got {inner_rows} rows x {inner_cols} columns"
            ),
            Self::TooFewSquares {
                squares_x,
                squares_y,
            } => write!(
                f,
                "a ChArUco board needs at least 2 squares per side, got {squares_x} x {squares_y}"
            ),
            Self::NonPositiveSize { name, value } => {
                write!(f, "the {name} must be positive and finite, got {value}")
            }
            Self::MarkerNotSmallerThanSquare {
                marker_size,
                square_size,
            } => write!(
                f,
                "the marker size {marker_size} must be smaller than the square size {square_size}"
            ),
            Self::DictionaryTooSmall {
                dictionary,
                needed,
                available,
            } => write!(
                f,
                "the board needs {needed} markers but {dictionary:?} has {available}"
            ),
            Self::MarkerIdCount { expected, given } => write!(
                f,
                "the board has {expected} marker squares, so it needs {expected} marker ids, got {given}"
            ),
            Self::DuplicateMarkerId(id) => write!(f, "marker id {id} is listed more than once"),
            Self::MarkerIdNotInDictionary { id, dictionary } => {
                write!(f, "marker id {id} is not in {dictionary:?}")
            }
        }
    }
}

impl core::error::Error for BoardError {}

fn check_size(name: &'static str, value: f64) -> Result<(), BoardError> {
    if value.is_finite() && value > 0.0 {
        Ok(())
    } else {
        Err(BoardError::NonPositiveSize { name, value })
    }
}

/// A plain chessboard: `inner_rows x inner_cols` inner corners of square
/// cells of `square_size`.
///
/// Cells are square. A rectangular cell is not supported: the detector's
/// lattice assumes one cell size in both directions.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChessboardBoard {
    inner_rows: u32,
    inner_cols: u32,
    square_size: f64,
}

impl ChessboardBoard {
    /// Any `inner_rows x inner_cols` of at least 2 x 2 and any positive square
    /// size, in any length unit.
    pub fn new(inner_rows: u32, inner_cols: u32, square_size: f64) -> Result<Self, BoardError> {
        if inner_rows < 2 || inner_cols < 2 {
            return Err(BoardError::TooFewInnerCorners {
                inner_rows,
                inner_cols,
            });
        }
        check_size("square size", square_size)?;
        Ok(Self {
            inner_rows,
            inner_cols,
            square_size,
        })
    }

    pub fn inner_rows(self) -> u32 {
        self.inner_rows
    }

    pub fn inner_cols(self) -> u32 {
        self.inner_cols
    }

    pub fn square_size(self) -> f64 {
        self.square_size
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
            x: f64::from(col) * self.square_size,
            y: f64::from(row) * self.square_size,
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
        CheckerboardPattern::new(self.inner_cols, self.inner_rows, self.square_size)
    }
}

/// Which squares of a ChArUco board carry markers.
///
/// - [`CharucoLayout::Standard`]: square `(0, 0)` is black, black squares have
///   `row + col` even, and the markers sit in the white squares.
/// - [`CharucoLayout::Legacy`]: OpenCV's `setLegacyPattern(true)`. The colours
///   are swapped when `squares_y` is even, so the first square of the top row
///   is a marker square on those boards. With an odd `squares_y` it is the
///   same as the standard layout.
///
/// Both were checked against OpenCV 4.13 `CharucoBoard` (the marker square of
/// every index, and the ids) for boards from 2 x 2 to 6 x 6.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CharucoLayout {
    #[default]
    Standard,
    Legacy,
}

/// A ChArUco board: a `squares_x x squares_y` chessboard whose marker squares
/// carry ArUco markers from `dictionary`.
///
/// Marker squares are numbered row-major (top row first, left to right); the
/// marker of marker square `index` is dictionary id [`CharucoBoard::marker_id`]
/// of that index. By default the ids are `0, 1, 2, ...`. Use
/// [`CharucoBoard::with_first_marker_id`] or [`CharucoBoard::with_marker_ids`]
/// for other ids.
///
/// Chessboard corner ids run row-major over the `(squares_x - 1) x
/// (squares_y - 1)` inner corners, on the same origin as the chessboard.
#[derive(Clone, Debug, PartialEq)]
pub struct CharucoBoard {
    squares_x: u32,
    squares_y: u32,
    square_size: f64,
    marker_size: f64,
    dictionary: ArucoDictionaryKind,
    layout: CharucoLayout,
    /// Dictionary id of each marker square, in marker-square order.
    marker_ids: Vec<u32>,
}

impl CharucoBoard {
    /// A standard-layout board with marker ids `0..marker_count`.
    ///
    /// Any `squares_x x squares_y` of at least 2 x 2, with `marker_size`
    /// smaller than `square_size` (both positive, any length unit), and a
    /// dictionary with at least one marker per marker square.
    pub fn new(
        squares_x: u32,
        squares_y: u32,
        square_size: f64,
        marker_size: f64,
        dictionary: ArucoDictionaryKind,
    ) -> Result<Self, BoardError> {
        if squares_x < 2 || squares_y < 2 {
            return Err(BoardError::TooFewSquares {
                squares_x,
                squares_y,
            });
        }
        check_size("square size", square_size)?;
        check_size("marker size", marker_size)?;
        if marker_size >= square_size {
            return Err(BoardError::MarkerNotSmallerThanSquare {
                marker_size,
                square_size,
            });
        }
        let count = marker_square_count(squares_x, squares_y);
        let available = dictionary_marker_count(dictionary);
        if count > available {
            return Err(BoardError::DictionaryTooSmall {
                dictionary,
                needed: count,
                available,
            });
        }
        let ids: Vec<u32> = (0..count as u32).collect();
        let board = Self {
            squares_x,
            squares_y,
            square_size,
            marker_size,
            dictionary,
            layout: CharucoLayout::Standard,
            marker_ids: ids.clone(),
        };
        board.validate_ids(&ids)?;
        Ok(board)
    }

    /// The same board with another square colouring (see [`CharucoLayout`]).
    pub fn with_layout(mut self, layout: CharucoLayout) -> Self {
        self.layout = layout;
        self
    }

    /// The same board with marker ids `first..first + marker_count`, in
    /// marker-square order.
    pub fn with_first_marker_id(mut self, first: u32) -> Result<Self, BoardError> {
        let ids: Vec<u32> = (0..self.marker_count())
            .map(|i| first.checked_add(i as u32))
            .collect::<Option<_>>()
            .ok_or(BoardError::MarkerIdNotInDictionary {
                id: first,
                dictionary: self.dictionary,
            })?;
        self.validate_ids(&ids)?;
        self.marker_ids = ids;
        Ok(self)
    }

    /// The same board with the given dictionary ids, one per marker square in
    /// marker-square order (the first id is the top row's first marker).
    pub fn with_marker_ids(mut self, ids: Vec<u32>) -> Result<Self, BoardError> {
        let expected = self.marker_count();
        if ids.len() != expected {
            return Err(BoardError::MarkerIdCount {
                expected,
                given: ids.len(),
            });
        }
        self.validate_ids(&ids)?;
        self.marker_ids = ids;
        Ok(self)
    }

    fn validate_ids(&self, ids: &[u32]) -> Result<(), BoardError> {
        let dict = dictionary(self.dictionary);
        let mut sorted = ids.to_vec();
        sorted.sort_unstable();
        for pair in sorted.windows(2) {
            if pair[0] == pair[1] {
                return Err(BoardError::DuplicateMarkerId(pair[0]));
            }
        }
        for &id in ids {
            if dict.marker_metadata(id).is_none() {
                return Err(BoardError::MarkerIdNotInDictionary {
                    id,
                    dictionary: self.dictionary,
                });
            }
        }
        Ok(())
    }

    pub fn squares_x(&self) -> u32 {
        self.squares_x
    }

    pub fn squares_y(&self) -> u32 {
        self.squares_y
    }

    pub fn square_size(&self) -> f64 {
        self.square_size
    }

    pub fn marker_size(&self) -> f64 {
        self.marker_size
    }

    pub fn dictionary(&self) -> ArucoDictionaryKind {
        self.dictionary
    }

    pub fn layout(&self) -> CharucoLayout {
        self.layout
    }

    /// Dictionary id of every marker square, in marker-square order.
    pub fn marker_ids(&self) -> &[u32] {
        &self.marker_ids
    }

    /// Inner corners: `(squares_x - 1) * (squares_y - 1)`.
    pub fn corner_count(&self) -> usize {
        (self.squares_x as usize - 1) * (self.squares_y as usize - 1)
    }

    /// Marker squares, one marker each.
    pub fn marker_count(&self) -> usize {
        marker_square_count(self.squares_x, self.squares_y)
    }

    /// Whether square `(row, col)` carries a marker.
    pub fn is_marker_square(&self, row: u32, col: u32) -> bool {
        let odd = (row + col) % 2 == 1;
        match self.layout {
            CharucoLayout::Standard => odd,
            CharucoLayout::Legacy if self.squares_y.is_multiple_of(2) => !odd,
            CharucoLayout::Legacy => odd,
        }
    }

    /// The `(row, col)` of the marker square with layout index `index`.
    pub fn marker_square(&self, index: usize) -> Option<(u32, u32)> {
        let mut seen = 0usize;
        for row in 0..self.squares_y {
            for col in 0..self.squares_x {
                if self.is_marker_square(row, col) {
                    if seen == index {
                        return Some((row, col));
                    }
                    seen += 1;
                }
            }
        }
        None
    }

    /// Dictionary id of the marker at layout index `index`.
    pub fn marker_id(&self, index: usize) -> Option<u32> {
        self.marker_ids.get(index).copied()
    }

    /// Layout index of the marker with dictionary id `id`, if the board has it.
    pub fn marker_index(&self, id: u32) -> Option<usize> {
        self.marker_ids.iter().position(|&m| m == id)
    }

    /// The four corners of the marker at layout index `index` in board
    /// coordinates, in marker order: top-left, top-right, bottom-right,
    /// bottom-left (clockwise on screen, as the ArUco detector reports them).
    /// The marker is centred in its square.
    pub fn marker_corners(&self, index: usize) -> Option<[Point2; 4]> {
        let (row, col) = self.marker_square(index)?;
        let s = self.square_size;
        let half = self.marker_size * 0.5;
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
    pub fn object_point(&self, id: u32) -> Option<Point2> {
        if id as usize >= self.corner_count() {
            return None;
        }
        let per_row = self.squares_x - 1;
        let row = id / per_row;
        let col = id % per_row;
        Some(Point2 {
            x: f64::from(col) * self.square_size,
            y: f64::from(row) * self.square_size,
        })
    }

    /// Object points of every chessboard corner, in id order.
    pub fn object_points(&self) -> Vec<Point2> {
        (0..self.corner_count() as u32)
            .filter_map(|id| self.object_point(id))
            .collect()
    }
}

/// Marker squares of a board: half of all squares, rounded down. The colours
/// alternate, and the legacy colouring of an even `squares_y` has an even
/// square count, so the rounding never matters there.
fn marker_square_count(squares_x: u32, squares_y: u32) -> usize {
    (squares_x as usize * squares_y as usize) / 2
}

fn dictionary_marker_count(kind: ArucoDictionaryKind) -> usize {
    dictionary(kind).marker_count
}
