//! `findContours` retrieval modes over the Suzuki-Abe border follower, with
//! OpenCV's contour order and `[next, prev, first_child, parent]` hierarchy.

#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{EidosError, MaskFrame};

use eidos_frame::validate_mask_dst;

use crate::{
    ContourApproximationMode, Contours, PointI, TehChinScratch, approximate_contour_teh_chin_into,
};

type EidosResult<T> = Result<T, EidosError>;

/// Which contours `findContours` returns and how they are linked
/// (`RETR_EXTERNAL`, `RETR_LIST`, `RETR_CCOMP`, `RETR_TREE`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, eidos_core::ParamEnum)]
pub enum ContourRetrievalMode {
    /// Outermost outer borders only (`RETR_EXTERNAL`).
    External,
    /// Every border, unlinked (`RETR_LIST`).
    List,
    /// Two levels (`RETR_CCOMP`): every outer border at the top, each hole
    /// under the outer border it lies in.
    Ccomp,
    /// The full nesting of outer borders and holes (`RETR_TREE`).
    #[default]
    Tree,
}

/// One contour's links in OpenCV's layout, `[next, prev, first_child,
/// parent]`: indices into the contours, `-1` for none.
pub type ContourLinks = [i32; 4];

/// Index of the next sibling in [`ContourLinks`].
pub const LINK_NEXT: usize = 0;
/// Index of the previous sibling in [`ContourLinks`].
pub const LINK_PREV: usize = 1;
/// Index of the first child in [`ContourLinks`].
pub const LINK_FIRST_CHILD: usize = 2;
/// Index of the parent in [`ContourLinks`].
pub const LINK_PARENT: usize = 3;

/// `cv::findContours`: traces a binary mask (non-zero is foreground, the
/// frame outside is background) with Suzuki-Abe border following and
/// returns the contours in OpenCV's order with OpenCV's hierarchy.
///
/// The border follower is OpenCV's: outer borders run counter-clockwise on
/// screen and holes clockwise, each starting at its first raster pixel, so
/// the points match OpenCV's for every approximation. Border numbers are
/// exact (OpenCV's wrap at 127 and re-traces to tell borders apart), so the
/// parents are the Suzuki-Abe ones.
///
/// Order: siblings run newest first (the reverse of the raster order their
/// borders were met in), and the contours are listed depth first, each
/// contour followed by its subtree.
pub struct ContourRetriever {
    mode: ContourRetrievalMode,
    approximation: ContourApproximationMode,
    /// Padded border-number plane: 0 background, 1 untraced foreground,
    /// `n` a pixel of border `n - 2`, `-n` one with background on its right.
    labels: Vec<i32>,
    borders: Vec<TracedBorder>,
    traced: Vec<Vec<PointI>>,
    spare_points: Vec<Vec<PointI>>,
    teh_chin_points: Vec<PointI>,
    teh_chin_scratch: TehChinScratch,
    contours: Contours,
    hierarchy: Vec<ContourLinks>,
    parents: Vec<Option<usize>>,
    first_child: Vec<Option<usize>>,
    next_sibling: Vec<Option<usize>>,
    prev_sibling: Vec<Option<usize>>,
    order: Vec<usize>,
    output_index: Vec<i32>,
    stack: Vec<usize>,
}

#[derive(Clone, Copy, Debug)]
struct TracedBorder {
    is_hole: bool,
    /// Enclosing border; `None` is the frame.
    parent: Option<usize>,
}

/// Steps of OpenCV's chain codes, counter-clockwise on screen from +x.
const CHAIN_DELTAS: [(i32, i32); 8] = [
    (1, 0),
    (1, -1),
    (0, -1),
    (-1, -1),
    (-1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
];

impl ContourRetriever {
    pub fn new(mode: ContourRetrievalMode, approximation: ContourApproximationMode) -> Self {
        Self {
            mode,
            approximation,
            labels: Vec::new(),
            borders: Vec::new(),
            traced: Vec::new(),
            spare_points: Vec::new(),
            teh_chin_points: Vec::new(),
            teh_chin_scratch: TehChinScratch::default(),
            contours: Contours::default(),
            hierarchy: Vec::new(),
            parents: Vec::new(),
            first_child: Vec::new(),
            next_sibling: Vec::new(),
            prev_sibling: Vec::new(),
            order: Vec::new(),
            output_index: Vec::new(),
            stack: Vec::new(),
        }
    }

    pub fn mode(&self) -> ContourRetrievalMode {
        self.mode
    }

    pub fn approximation(&self) -> ContourApproximationMode {
        self.approximation
    }

    /// Traces `mask`; the contours and their links stay valid until the
    /// next call.
    pub fn apply(&mut self, mask: &MaskFrame) -> EidosResult<(&Contours, &[ContourLinks])> {
        validate_mask_dst(mask)?;
        let rows = mask.as_frame().visible_rows(0)?;
        let width = rows.row_bytes();
        let height = rows.len();
        let padded_width = width + 2;
        let pixels = padded_width
            .checked_mul(height + 2)
            .filter(|&pixels| pixels < i32::MAX as usize)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "contour retrieval label plane is too large",
            })?;
        self.labels.clear();
        self.labels.resize(pixels, 0);
        for y in 0..height {
            let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
                reason: "contour row is outside frame data",
            })?;
            let base = (y + 1) * padded_width + 1;
            for (label, &value) in self.labels[base..base + width]
                .iter_mut()
                .zip(&row.data()[..width])
            {
                *label = i32::from(value != 0);
            }
        }
        self.trace(padded_width, height + 2);
        self.link();
        Ok((&self.contours, &self.hierarchy))
    }

    pub fn contours(&self) -> &Contours {
        &self.contours
    }

    pub fn hierarchy(&self) -> &[ContourLinks] {
        &self.hierarchy
    }

    /// The raster scan of OpenCV's `findContours` over the padded plane.
    fn trace(&mut self, width: usize, height: usize) {
        self.spare_points.append(&mut self.traced);
        self.borders.clear();
        for y in 1..height - 1 {
            // Last border met on this row; `None` is the frame.
            let mut last_border: Option<usize> = None;
            let mut prev = 0i32;
            let mut x = 1;
            while x < width - 1 {
                let p = self.labels[y * width + x];
                if p == prev {
                    x += 1;
                    continue;
                }
                let is_outer = prev == 0 && p == 1;
                let is_hole = !is_outer && p == 0 && prev >= 1;
                if !is_outer && !is_hole {
                    if p != 0 && p != 1 {
                        last_border = Some(p.unsigned_abs() as usize - 2);
                    }
                    prev = p;
                    x += 1;
                    continue;
                }
                if is_hole && prev != 1 {
                    last_border = Some(prev as usize - 2);
                }
                // Suzuki-Abe: a border of the last border's kind shares its
                // parent; one of the other kind lies inside it.
                let parent = match last_border {
                    None => None,
                    Some(border) if self.borders[border].is_hole == is_hole => {
                        self.borders[border].parent
                    }
                    Some(border) => Some(border),
                };
                let start_x = x - usize::from(is_hole);
                let border = self.borders.len();
                self.borders.push(TracedBorder { is_hole, parent });
                let mut points = self.spare_points.pop().unwrap_or_default();
                points.clear();
                self.follow_border(width, start_x, y, border, is_hole, &mut points);
                self.traced.push(points);
                // The start pixel now carries a border number.
                let start = self.labels[y * width + start_x];
                last_border = Some(start.unsigned_abs() as usize - 2);
                prev = self.labels[y * width + x];
                x += 1;
            }
        }
    }

    /// OpenCV's `icvFetchContourEx`: follows one border from `(x, y)`,
    /// marking it with border number `border + 2`, into `points`.
    fn follow_border(
        &mut self,
        width: usize,
        x: usize,
        y: usize,
        border: usize,
        is_hole: bool,
        points: &mut Vec<PointI>,
    ) {
        let nbd = border as i32 + 2;
        let every_point = self.approximation != ContourApproximationMode::ChainApproxSimple;
        let delta = |s: usize| {
            let (dx, dy) = CHAIN_DELTAS[s & 7];
            dx as isize + dy as isize * width as isize
        };
        let labels = &mut self.labels;
        let i0 = y * width + x;
        let mut pt = PointI {
            x: x as i32 - 1,
            y: y as i32 - 1,
        };
        let first_end = if is_hole { 0 } else { 4 };
        let mut s = first_end;
        let mut i1;
        loop {
            s = (s + 7) & 7;
            i1 = i0.wrapping_add_signed(delta(s));
            if labels[i1] != 0 || s == first_end {
                break;
            }
        }
        if s == first_end {
            // A lone pixel.
            labels[i0] = -nbd;
            points.push(pt);
            return;
        }
        let mut i3 = i0;
        let mut prev_s = s ^ 4;
        loop {
            let s_end = s;
            let mut i4 = i3;
            while s < 15 {
                s += 1;
                i4 = i3.wrapping_add_signed(delta(s));
                if labels[i4] != 0 {
                    break;
                }
            }
            s &= 7;
            // Background on the right was passed: mark the pixel as a
            // right border pixel, else claim it if untraced.
            if s.wrapping_sub(1) < s_end {
                labels[i3] = -nbd;
            } else if labels[i3] == 1 {
                labels[i3] = nbd;
            }
            if every_point || s != prev_s {
                points.push(pt);
            }
            prev_s = s;
            let (dx, dy) = CHAIN_DELTAS[s];
            pt.x += dx;
            pt.y += dy;
            if i4 == i0 && i3 == i1 {
                break;
            }
            i3 = i4;
            s = (s + 4) & 7;
        }
    }

    /// Links the raster-order Suzuki-Abe tree in the mode's shape and
    /// OpenCV's order, approximating the kept contours.
    fn link(&mut self) {
        let count = self.borders.len();
        let mode = self.mode;
        // The mode's parent of every traced border (`count` is the root);
        // `None` drops the border (`External` keeps only the top outers).
        self.parents.clear();
        self.parents.extend(self.borders.iter().map(|border| {
            let root = Some(count);
            match mode {
                ContourRetrievalMode::Tree => Some(border.parent.unwrap_or(count)),
                ContourRetrievalMode::List => root,
                ContourRetrievalMode::Ccomp if border.is_hole => {
                    Some(border.parent.unwrap_or(count))
                }
                ContourRetrievalMode::Ccomp => root,
                ContourRetrievalMode::External => {
                    (!border.is_hole && border.parent.is_none()).then_some(count)
                }
            }
        }));

        // Children lists, the newest child first, as OpenCV prepends them.
        self.first_child.clear();
        self.first_child.resize(count + 1, None);
        self.next_sibling.clear();
        self.next_sibling.resize(count, None);
        self.prev_sibling.clear();
        self.prev_sibling.resize(count, None);
        for (index, parent) in self.parents.iter().enumerate() {
            let Some(parent) = *parent else {
                continue;
            };
            if let Some(head) = self.first_child[parent] {
                self.prev_sibling[head] = Some(index);
            }
            self.next_sibling[index] = self.first_child[parent];
            self.first_child[parent] = Some(index);
        }

        // Depth-first order, each node before its subtree.
        self.order.clear();
        self.stack.clear();
        push_children(
            &mut self.stack,
            &self.first_child,
            &self.next_sibling,
            count,
        );
        while let Some(index) = self.stack.pop() {
            self.order.push(index);
            push_children(
                &mut self.stack,
                &self.first_child,
                &self.next_sibling,
                index,
            );
        }
        self.output_index.clear();
        self.output_index.resize(count + 1, -1);
        for (position, &index) in self.order.iter().enumerate() {
            self.output_index[index] = position as i32;
        }

        let output_index = &self.output_index;
        let map = |index: Option<usize>| index.map_or(-1, |index| output_index[index]);
        self.hierarchy.clear();
        self.hierarchy.extend(self.order.iter().map(|&index| {
            [
                map(self.next_sibling[index]),
                map(self.prev_sibling[index]),
                map(self.first_child[index]),
                map(self.parents[index]),
            ]
        }));
        let curvature = self.approximation.teh_chin_curvature();
        self.contours.items.truncate(self.order.len());
        for (out, &index) in self.order.iter().enumerate() {
            let traced = &self.traced[index];
            let points = match curvature {
                Some(curvature) => {
                    approximate_contour_teh_chin_into(
                        traced,
                        curvature,
                        &mut self.teh_chin_points,
                        &mut self.teh_chin_scratch,
                    );
                    &self.teh_chin_points
                }
                None => traced,
            };
            match self.contours.items.get_mut(out) {
                Some(slot) => {
                    slot.points.clear();
                    slot.points.extend_from_slice(points);
                }
                None => self.contours.items.push(crate::Contour {
                    points: points.clone(),
                }),
            }
        }
    }
}

/// Pushes `node`'s children so that the first child pops first.
fn push_children(
    stack: &mut Vec<usize>,
    first_child: &[Option<usize>],
    next_sibling: &[Option<usize>],
    node: usize,
) {
    let start = stack.len();
    let mut child = first_child[node];
    while let Some(index) = child {
        stack.push(index);
        child = next_sibling[index];
    }
    stack[start..].reverse();
}

/// One-shot [`ContourRetriever::apply`]: the contours and their links.
pub fn find_contours(
    mask: &MaskFrame,
    mode: ContourRetrievalMode,
    approximation: ContourApproximationMode,
) -> EidosResult<(Contours, Vec<ContourLinks>)> {
    let mut retriever = ContourRetriever::new(mode, approximation);
    retriever.apply(mask)?;
    Ok((retriever.contours, retriever.hierarchy))
}
